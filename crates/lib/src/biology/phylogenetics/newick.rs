//! Rooted tree representation and Newick I/O, including apostrophe-quoted
//! labels and optional finite branch lengths. Bracketed annotations are unsupported.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub label: String,
    pub length: Option<f64>,
    pub children: Vec<Node>,
}
struct Reader<'a> {
    s: std::iter::Peekable<std::str::Chars<'a>>,
}
impl Reader<'_> {
    fn ws(&mut self) {
        while self.s.next_if(|c| c.is_whitespace()).is_some() {}
    }
    fn node(&mut self, depth: usize) -> Result<Node, &'static str> {
        if depth > 256 {
            return Err("tree too deep");
        }
        self.ws();
        let mut children = Vec::new();
        if self.s.next_if_eq(&'(').is_some() {
            loop {
                children.push(self.node(depth + 1)?);
                self.ws();
                match self.s.next() {
                    Some(',') => continue,
                    Some(')') => break,
                    _ => return Err("expected comma or closing parenthesis"),
                }
            }
        }
        self.ws();
        let mut label = String::new();
        let quoted = self.s.next_if_eq(&'\'').is_some();
        if quoted {
            loop {
                match self.s.next() {
                    None => return Err("unclosed label"),
                    Some('\'') => {
                        if self.s.next_if_eq(&'\'').is_some() {
                            label.push('\'')
                        } else {
                            break;
                        }
                    }
                    Some(c) => label.push(c),
                }
            }
        } else {
            while let Some(c) = self
                .s
                .next_if(|c| !c.is_whitespace() && !"(),:;[]'".contains(*c))
            {
                label.push(c);
            }
        }
        self.ws();
        let mut length = None;
        if self.s.next_if_eq(&':').is_some() {
            self.ws();
            let mut number = String::new();
            while let Some(c) = self
                .s
                .next_if(|c| c.is_ascii_digit() || "+-.Ee".contains(*c))
            {
                number.push(c);
            }
            length = Some(
                number
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .ok_or("invalid branch length")?,
            );
        }
        if children.is_empty() && label.is_empty() && !quoted && length.is_none() {
            return Err("missing leaf");
        }
        Ok(Node {
            label,
            length,
            children,
        })
    }
}
impl Node {
    pub fn from_newick(s: &str) -> Result<Self, &'static str> {
        let mut r = Reader {
            s: s.chars().peekable(),
        };
        let root = r.node(0)?;
        r.ws();
        if r.s.next() != Some(';') {
            return Err("missing terminator");
        }
        r.ws();
        if r.s.next().is_some() {
            return Err("trailing content");
        }
        Ok(root)
    }
    pub fn to_newick(&self) -> Result<String, &'static str> {
        fn write(n: &Node, out: &mut String, depth: usize) -> Result<(), &'static str> {
            if depth > 256 {
                return Err("tree too deep");
            }
            if !n.children.is_empty() {
                out.push('(');
                for (i, c) in n.children.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(c, out, depth + 1)?;
                }
                out.push(')');
            }
            if (n.children.is_empty() && n.label.is_empty())
                || n.label
                    .chars()
                    .any(|c| c.is_whitespace() || "(),:;[]'".contains(c))
            {
                out.push('\'');
                out.push_str(&n.label.replace('\'', "''"));
                out.push('\'');
            } else {
                out.push_str(&n.label);
            }
            if let Some(x) = n.length {
                if !x.is_finite() {
                    return Err("invalid branch length");
                }
                out.push(':');
                out.push_str(&x.to_string());
            }
            Ok(())
        }
        let mut s = String::new();
        write(self, &mut s, 0)?;
        s.push(';');
        Ok(s)
    }
}

impl Node {
    /// Builds a labeled ultrametric tree from UPGMA merge heights.
    pub fn upgma(labels: &[String], distances: &[Vec<f64>]) -> Result<Self, &'static str> {
        let n = labels.len();
        if n == 0 || distances.len() != n || distances.iter().any(|r| r.len() != n) {
            return Err("distance matrix shape");
        }
        for (i, row) in distances.iter().enumerate() {
            for (j, &d) in row.iter().enumerate() {
                if !d.is_finite() || d < 0. || d != distances[j][i] || (i == j && d != 0.) {
                    return Err("invalid distance matrix");
                }
            }
        }
        let mut nodes: Vec<_> = labels
            .iter()
            .map(|label| {
                Some((
                    Node {
                        label: label.clone(),
                        length: None,
                        children: vec![],
                    },
                    0.,
                ))
            })
            .collect();
        for (i, j, height) in super::tree::upgma(distances) {
            let mut children = Vec::new();
            for index in [i, j] {
                let (mut node, h) = nodes[index].take().ok_or("invalid merge")?;
                node.length = Some(height - h);
                children.push(node);
            }
            nodes.push(Some((
                Node {
                    label: String::new(),
                    length: None,
                    children,
                },
                height,
            )));
        }
        Ok(nodes.pop().flatten().ok_or("empty tree")?.0)
    }
}
