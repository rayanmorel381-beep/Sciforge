//! Connectivity-only SMILES subset: organic subset atoms, aromatic lowercase
//! atoms, branches, disconnected fragments, rings 0–9, and simple bond orders.
//! Includes bracket atoms, tetrahedral winding, SMARTS subsets and circular fingerprints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bond {
    Single,
    Double,
    Triple,
    Aromatic,
}
#[derive(Clone, Debug)]
pub struct Molecule {
    atoms: Vec<String>,
    properties: Vec<AtomProperties>,
    neighbor_order: Vec<Vec<usize>>,
    fragment_start: Vec<bool>,
    directions: Vec<(usize, usize, i8)>,
    bonds: Vec<(usize, usize, Bond)>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtomProperties {
    pub bracketed: bool,
    pub formal_charge: i16,
    pub explicit_hydrogens: Option<u8>,
    /// SMILES-local tetrahedral winding; reversing neighbour order reverses this sign.
    pub winding: i8,
}
fn bracket_atom(text: &str) -> Result<(String, AtomProperties), &'static str> {
    let mut chars = text.chars().peekable();
    let first = chars.next().ok_or("empty atom")?;
    if !first.is_ascii_alphabetic() {
        return Err("unsupported element");
    }
    let mut symbol = first.to_string();
    if first.is_ascii_uppercase() && chars.peek().is_some_and(|c| c.is_ascii_lowercase()) {
        symbol.push(chars.next().unwrap());
    }
    let mut p = AtomProperties {
        bracketed: true,
        ..Default::default()
    };
    if chars.next_if_eq(&'@').is_some() {
        p.winding = if chars.next_if_eq(&'@').is_some() {
            1
        } else {
            -1
        };
    }
    if chars.next_if_eq(&'H').is_some() {
        let num: String = std::iter::from_fn(|| chars.next_if(char::is_ascii_digit)).collect();
        p.explicit_hydrogens = Some(if num.is_empty() {
            1
        } else {
            num.parse().map_err(|_| "invalid H count")?
        });
    }
    if let Some(sign) = chars.next_if(|c| matches!(c, '+' | '-')) {
        let num: String = std::iter::from_fn(|| chars.next_if(char::is_ascii_digit)).collect();
        let magnitude = if num.is_empty() {
            i16::try_from(1 + std::iter::from_fn(|| chars.next_if_eq(&sign)).count())
                .map_err(|_| "charge too large")?
        } else {
            num.parse::<i16>().map_err(|_| "invalid charge")?
        };
        p.formal_charge = if sign == '-' { -magnitude } else { magnitude };
    }
    if chars.next().is_some() {
        return Err("unsupported bracket atom");
    }
    Ok((symbol, p))
}

impl Molecule {
    pub fn atoms(&self) -> &[String] {
        &self.atoms
    }
    pub fn atom_properties(&self) -> &[AtomProperties] {
        &self.properties
    }
    pub fn bonds(&self) -> &[(usize, usize, Bond)] {
        &self.bonds
    }
    fn bond(&self, a: usize, b: usize) -> Option<Bond> {
        self.bonds
            .iter()
            .find_map(|&(i, j, k)| ((i == a && j == b) || (i == b && j == a)).then_some(k))
    }
    fn connect(&mut self, a: usize, b: usize, kind: Option<Bond>) -> Result<(), &'static str> {
        if a == b || self.bond(a, b).is_some() {
            return Err("duplicate or self bond");
        }
        let aromatic = |i: usize| self.atoms[i].as_bytes()[0].is_ascii_lowercase();
        self.bonds.push((
            a,
            b,
            kind.unwrap_or(if aromatic(a) && aromatic(b) {
                Bond::Aromatic
            } else {
                Bond::Single
            }),
        ));
        Ok(())
    }
    pub fn from_smiles(text: &str) -> Result<Self, &'static str> {
        Self::parse_graph(text, &mut |_, _, _| {})
    }
    fn parse_graph(
        text: &str,
        mark: &mut dyn FnMut(usize, usize, Option<Bond>),
    ) -> Result<Self, &'static str> {
        let mut mol = Self {
            atoms: vec![],
            properties: vec![],
            neighbor_order: vec![],
            fragment_start: vec![],
            directions: vec![],
            bonds: vec![],
        };
        let mut chars = text.chars().peekable();
        let mut current: Option<usize> = None;
        let mut branches = Vec::new();
        type OpenRing = (usize, Option<Bond>, usize, i8);
        let mut rings: [Option<OpenRing>; 10] = [None; 10];
        let mut pending = None;
        let mut direction = 0;
        let mut branch_start = false;
        while let Some(c) = chars.next() {
            match c {
                'B' | 'C' | 'N' | 'O' | 'P' | 'S' | 'F' | 'I' | 'b' | 'c' | 'n' | 'o' | 'p'
                | 's' | '[' => {
                    let mut atom = c.to_string();
                    if (c == 'C' && chars.peek() == Some(&'l'))
                        || (c == 'B' && chars.peek() == Some(&'r'))
                    {
                        atom.push(chars.next().unwrap());
                    }
                    let mut prop = AtomProperties::default();
                    if c == '[' {
                        let mut body = String::new();
                        loop {
                            match chars.next() {
                                Some(']') => break,
                                Some(v) => body.push(v),
                                None => return Err("unterminated bracket atom"),
                            }
                        }
                        (atom, prop) = bracket_atom(&body)?;
                    }
                    mol.properties.push(prop);
                    let idx = mol.atoms.len();
                    mol.atoms.push(atom);
                    mol.fragment_start.push(current.is_none());
                    mol.neighbor_order.push(Vec::new());
                    if let Some(i) = current {
                        mol.neighbor_order[i].push(idx);
                        mol.neighbor_order[idx].push(i);
                        if direction != 0 {
                            mol.directions.push((i, idx, direction));
                            direction = 0;
                        }
                        mark(i, idx, pending);
                        mol.connect(i, idx, pending.take())?;
                    }
                    current = Some(idx);
                    branch_start = false;
                }
                '/' | '\\' => {
                    if pending.is_some() || current.is_none() {
                        return Err("unexpected directional bond");
                    }
                    pending = Some(Bond::Single);
                    direction = if c == '/' { 1 } else { -1 };
                }
                '-' | '=' | '#' | ':' => {
                    if current.is_none() || pending.is_some() {
                        return Err("unexpected bond");
                    }
                    pending = Some(match c {
                        '-' => Bond::Single,
                        '=' => Bond::Double,
                        '#' => Bond::Triple,
                        _ => Bond::Aromatic,
                    });
                }
                '(' if !branch_start && pending.is_none() => {
                    branches.push(current.ok_or("missing branch parent")?);
                    branch_start = true;
                }
                ')' if !branch_start && pending.is_none() && current.is_some() => {
                    current = Some(branches.pop().ok_or("unmatched branch")?)
                }
                '.' if !branch_start
                    && pending.is_none()
                    && current.is_some()
                    && branches.is_empty() =>
                {
                    current = None
                }
                '0'..='9' if !branch_start => {
                    let i = current.ok_or("missing ring atom")?;
                    let slot = &mut rings[(c as u8 - b'0') as usize];
                    let kind = pending.take();
                    if let Some((j, first, pos, d)) = slot.take() {
                        mol.neighbor_order[j][pos] = i;
                        mol.neighbor_order[i].push(j);
                        if d != 0 && direction != 0 && d != -direction {
                            return Err("inconsistent ring direction");
                        }
                        if d != 0 {
                            mol.directions.push((j, i, d));
                        } else if direction != 0 {
                            mol.directions.push((i, j, direction));
                        }
                        direction = 0;
                        if first.is_some() && kind.is_some() && first != kind {
                            return Err("conflicting ring bonds");
                        }
                        mark(i, j, first.or(kind));
                        mol.connect(i, j, first.or(kind))?;
                    } else {
                        *slot = Some((i, kind, mol.neighbor_order[i].len(), direction));
                        direction = 0;
                        mol.neighbor_order[i].push(usize::MAX);
                    }
                }
                _ => return Err("unsupported or invalid SMILES"),
            }
        }
        if current.is_none()
            || pending.is_some()
            || !branches.is_empty()
            || rings.iter().any(Option::is_some)
        {
            Err("incomplete SMILES")
        } else {
            Ok(mol)
        }
    }
    /// First exact labeled subgraph match; indices are returned in pattern atom order.
    pub fn find_substructure(&self, pattern: &Self) -> Option<Vec<usize>> {
        self.match_atoms(
            pattern,
            &|i, j| {
                pattern.atoms[i] == self.atoms[j]
                    && pattern.properties[i].formal_charge == self.properties[j].formal_charge
                    && pattern.properties[i]
                        .explicit_hydrogens
                        .is_none_or(|h| Some(h) == self.properties[j].explicit_hydrogens)
            },
            &|i, k, b| pattern.bond(i, k) == Some(b),
        )
    }
    fn match_atoms(
        &self,
        pattern: &Self,
        accepts: &dyn Fn(usize, usize) -> bool,
        bond_matches: &dyn Fn(usize, usize, Bond) -> bool,
    ) -> Option<Vec<usize>> {
        fn search(
            host: &Molecule,
            p: &Molecule,
            path: &mut Vec<usize>,
            accepts: &dyn Fn(usize, usize) -> bool,
            bond_matches: &dyn Fn(usize, usize, Bond) -> bool,
        ) -> bool {
            let i = path.len();
            if i == p.atoms.len() {
                return host.stereo_matches(p, path);
            }
            for j in 0..host.atoms.len() {
                if !accepts(i, j)
                    || path.contains(&j)
                    || path.iter().enumerate().any(|(k, &v)| {
                        p.bond(i, k).is_some()
                            && !host.bond(j, v).is_some_and(|b| bond_matches(i, k, b))
                    })
                {
                    continue;
                }
                path.push(j);
                if search(host, p, path, accepts, bond_matches) {
                    return true;
                }
                path.pop();
            }
            false
        }
        let mut path = Vec::new();
        search(self, pattern, &mut path, accepts, bond_matches).then_some(path)
    }
}

impl Molecule {
    /// Connectivity SMARTS subset: wildcard, element alternatives such as
    /// `[N,O]`, and explicit bond orders, branches and rings. Atom properties,
    /// rooted recursive expressions and tetrahedral winding are supported.
    pub fn find_smarts(&self, query: &str) -> Result<Option<Vec<usize>>, &'static str> {
        self.smarts_at(query, None, 0)
    }
    fn smarts_at(
        &self,
        query: &str,
        anchor: Option<usize>,
        depth: usize,
    ) -> Result<Option<Vec<usize>>, &'static str> {
        if depth > 32 {
            return Err("SMARTS recursion too deep");
        }
        let mut skeleton = String::new();
        let mut predicates: Vec<Vec<String>> = Vec::new();
        let mut chars = query.chars().peekable();
        while let Some(ch) = chars.next() {
            let names = match ch {
                '*' => Vec::new(),
                '[' => {
                    let mut body = String::new();
                    let mut nested = 0;
                    loop {
                        match chars.next() {
                            Some(']') if nested == 0 => break,
                            Some(']') => {
                                nested -= 1;
                                body.push(']');
                            }
                            Some('[') => {
                                nested += 1;
                                body.push('[');
                            }
                            Some(c) => body.push(c),
                            None => return Err("unterminated SMARTS atom"),
                        }
                    }
                    let list: Vec<_> = if body.starts_with("$(") && body.ends_with(')') {
                        vec![body]
                    } else {
                        body.split(',').map(str::to_owned).collect()
                    };
                    list
                }
                c if c.is_ascii_alphabetic() => {
                    let mut name = c.to_string();
                    if (c == 'C' && chars.peek() == Some(&'l'))
                        || (c == 'B' && chars.peek() == Some(&'r'))
                    {
                        name.push(chars.next().unwrap());
                    }
                    Self::from_smiles(&name)?;
                    vec![name]
                }
                c => {
                    skeleton.push(c);
                    continue;
                }
            };
            skeleton.push('C');
            predicates.push(names);
        }
        let mut allowed = Vec::new();
        let mut props = Vec::new();
        for names in predicates {
            let mut mask = vec![names.is_empty(); self.atoms.len()];
            let mut stereotype = AtomProperties::default();
            let alternatives = names.len();
            for name in names {
                if let Some(inner) = name.strip_prefix("$(").and_then(|s| s.strip_suffix(')')) {
                    for (j, hit) in mask.iter_mut().enumerate() {
                        *hit |= self.smarts_at(inner, Some(j), depth + 1)?.is_some();
                    }
                } else {
                    let (symbol, prop) = bracket_atom(&name)?;
                    if prop.winding != 0 {
                        if alternatives != 1 {
                            return Err("ambiguous stereochemical alternatives");
                        }
                        stereotype = prop.clone();
                    }
                    for (j, hit) in mask.iter_mut().enumerate() {
                        let p = &self.properties[j];
                        *hit |= self.atoms[j] == symbol
                            && (!name.contains(['+', '-'])
                                || p.formal_charge == prop.formal_charge)
                            && prop
                                .explicit_hydrogens
                                .is_none_or(|h| p.explicit_hydrogens == Some(h));
                    }
                }
            }
            allowed.push(mask);
            props.push(stereotype);
        }
        let mut bonds = std::collections::BTreeMap::new();
        let mut pattern = Self::parse_graph(&skeleton, &mut |i, j, b| {
            bonds.insert((i.min(j), i.max(j)), b);
        })?;
        pattern.properties = props;
        Ok(self.match_atoms(
            &pattern,
            &|i, j| (i != 0 || anchor.is_none_or(|v| v == j)) && allowed[i][j],
            &|i, j, b| match bonds[&(i.min(j), i.max(j))] {
                Some(order) => order == b,
                None => matches!(b, Bond::Single | Bond::Aromatic),
            },
        ))
    }

    /// Tanimoto similarity of the two circular feature sets.
    pub fn circular_similarity(&self, other: &Self, radius: usize) -> f64 {
        let a = self.circular_fingerprint(radius);
        let b = other.circular_fingerprint(radius);
        a.intersection(&b).count() as f64 / a.union(&b).count() as f64
    }

    /// Circular (Morgan-style) connectivity fingerprint using stable FNV-1a
    /// identifiers. Labels are specific to SciForge's molecular graph model.
    pub fn circular_fingerprint(&self, radius: usize) -> std::collections::BTreeSet<u64> {
        fn hash(bytes: impl IntoIterator<Item = u8>) -> u64 {
            bytes.into_iter().fold(14695981039346656037, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(1099511628211)
            })
        }
        let mut neighbors = vec![Vec::new(); self.atoms.len()];
        for &(i, j, b) in &self.bonds {
            neighbors[i].push((b as u8, j));
            neighbors[j].push((b as u8, i));
        }
        let mut labels: Vec<_> = self
            .atoms
            .iter()
            .zip(&self.properties)
            .map(|(a, p)| {
                if p.formal_charge == 0 && p.explicit_hydrogens.is_none() {
                    hash(a.bytes())
                } else {
                    hash(
                        a.bytes()
                            .chain(p.formal_charge.to_le_bytes())
                            .chain([p.explicit_hydrogens.unwrap_or(0)]),
                    )
                }
            })
            .collect();
        let mut result = labels
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        for _ in 0..radius {
            labels = neighbors
                .iter()
                .enumerate()
                .map(|(i, adj)| {
                    let mut env: Vec<_> = adj.iter().map(|&(b, j)| (b, labels[j])).collect();
                    env.sort_unstable();
                    let mut bytes = labels[i].to_le_bytes().to_vec();
                    for (b, id) in env {
                        bytes.push(b);
                        bytes.extend(id.to_le_bytes());
                    }
                    hash(bytes)
                })
                .collect();
            result.extend(labels.iter().copied());
        }
        result
    }
}

impl Molecule {
    /// Perceive alternating six-membered carbon/nitrogen aromatic rings.
    pub fn perceive_aromaticity(&mut self) {
        let mut adj = vec![Vec::new(); self.atoms.len()];
        for (k, &(i, j, b)) in self.bonds.iter().enumerate() {
            if matches!(b, Bond::Single | Bond::Double) {
                adj[i].push((j, k, b));
                adj[j].push((i, k, b));
            }
        }
        let mut marked = std::collections::BTreeSet::new();
        for start in 0..adj.len() {
            let mut stack = vec![(start, vec![start], Vec::new(), Bond::Single)];
            while let Some((i, path, edges, want)) = stack.pop() {
                if !matches!(self.atoms[i].as_str(), "C" | "N") {
                    continue;
                }
                for &(j, k, b) in &adj[i] {
                    if b != want {
                        continue;
                    }
                    if path.len() == 6 {
                        if j == start {
                            marked.extend(edges.iter().copied());
                            marked.insert(k);
                        }
                        continue;
                    }
                    if j < start || path.contains(&j) {
                        continue;
                    }
                    let mut p = path.clone();
                    p.push(j);
                    let mut e = edges.clone();
                    e.push(k);
                    stack.push((
                        j,
                        p,
                        e,
                        if want == Bond::Single {
                            Bond::Double
                        } else {
                            Bond::Single
                        },
                    ));
                }
            }
        }
        for k in marked {
            let (a, b, order) = &mut self.bonds[k];
            *order = Bond::Aromatic;
            self.atoms[*a].make_ascii_lowercase();
            self.atoms[*b].make_ascii_lowercase();
        }
    }
    fn stereo_matches(&self, pattern: &Self, path: &[usize]) -> bool {
        for (i, p) in pattern.properties.iter().enumerate() {
            if p.winding == 0 {
                continue;
            }
            let host = path[i];
            let h = &self.properties[host];
            if h.winding == 0 {
                return false;
            }
            let src = &pattern.neighbor_order[i];
            let dst = &self.neighbor_order[host];
            if src.len() != dst.len() {
                return false;
            }
            let order: Vec<_> = src
                .iter()
                .map(|&j| dst.iter().position(|v| *v == path[j]).unwrap())
                .collect();
            let mut winding = p.winding;
            for (k, v) in order.iter().enumerate() {
                for w in &order[k + 1..] {
                    if w < v {
                        winding = -winding;
                    }
                }
            }
            // A virtual H is first for the initial atom and last elsewhere.
            if p.explicit_hydrogens == Some(1)
                && pattern.fragment_start[i] != self.fragment_start[host]
            {
                winding = -winding;
            }
            if winding != h.winding {
                return false;
            }
        }
        let dir = |mol: &Self, a, b| {
            mol.directions.iter().find_map(|&(i, j, s)| {
                if a == i && b == j {
                    Some(s)
                } else if a == j && b == i {
                    Some(-s)
                } else {
                    None
                }
            })
        };
        for &(a, b, order) in &pattern.bonds {
            if order != Bond::Double {
                continue;
            }
            for &x in &pattern.neighbor_order[a] {
                for &y in &pattern.neighbor_order[b] {
                    let (Some(left), Some(right)) = (dir(pattern, a, x), dir(pattern, b, y)) else {
                        continue;
                    };
                    let host_dir = |center, other, ligand| {
                        dir(self, center, ligand).or_else(|| {
                            self.neighbor_order[center]
                                .iter()
                                .filter(|&&v| v != other && v != ligand)
                                .find_map(|&v| dir(self, center, v).map(|s| -s))
                        })
                    };
                    let (Some(l), Some(r)) = (
                        host_dir(path[a], path[b], path[x]),
                        host_dir(path[b], path[a], path[y]),
                    ) else {
                        return false;
                    };
                    if l * r != left * right {
                        return false;
                    }
                }
            }
        }
        true
    }
}

impl Molecule {
    /// Unfolded Morgan count fingerprint, default connectivity and bond
    /// invariants, ring flags on, chirality off. Supports organic-subset atoms.
    pub fn morgan_counts(
        &self,
        radius: u32,
    ) -> Result<std::collections::BTreeMap<u32, u32>, &'static str> {
        use std::collections::{BTreeMap, BTreeSet};
        fn combine(h: u32, value: u32) -> u32 {
            h ^ value
                .wrapping_add(0x9e3779b9)
                .wrapping_add(h << 6)
                .wrapping_add(h >> 2)
        }
        let mut mol = self.clone();
        mol.perceive_aromaticity();
        let n = mol.atoms.len();
        let mut adj = vec![Vec::new(); n];
        for (id, &(i, j, b)) in mol.bonds.iter().enumerate() {
            let bt = match b {
                Bond::Single => 1,
                Bond::Double => 2,
                Bond::Triple => 3,
                Bond::Aromatic => 12,
            };
            adj[i].push((j, id, bt));
            adj[j].push((i, id, bt));
        }
        let mut labels = Vec::new();
        let mut result = BTreeMap::new();
        for (i, atom) in mol.atoms.iter().enumerate() {
            let p = &mol.properties[i];
            let (z, valence): (u32, i32) = match atom.to_ascii_uppercase().as_str() {
                "B" => (5, 3),
                "C" => (6, 4),
                "N" => (7, 3),
                "O" => (8, 2),
                "F" => (9, 1),
                "P" => (15, 3),
                "S" => (16, 2),
                "CL" => (17, 1),
                "BR" => (35, 1),
                "I" => (53, 1),
                _ => return Err("unsupported Morgan atom"),
            };
            let valence = match z {
                7 | 8 | 16 => valence + i32::from(p.formal_charge),
                _ => valence,
            };
            let bond_valence = adj[i]
                .iter()
                .map(|&(_, _, b)| if b == 12 { 1.5 } else { f64::from(b) })
                .sum::<f64>();
            let hs = u32::from(p.explicit_hydrogens.unwrap_or_else(|| {
                if p.bracketed {
                    0
                } else {
                    (f64::from(valence) - bond_valence).max(0.) as u8
                }
            }));
            let mut label = [z, adj[i].len() as u32 + hs, hs, p.formal_charge as u32, 0]
                .into_iter()
                .fold(0, combine);
            // A cycle through i exists when two neighbours connect without i.
            if adj[i].len() >= 2 {
                let mut visited = BTreeSet::from([i]);
                let mut cyclic = false;
                for &(start, _, _) in &adj[i] {
                    if visited.contains(&start) {
                        cyclic = true;
                        break;
                    }
                    let mut stack = vec![start];
                    while let Some(j) = stack.pop() {
                        if visited.insert(j) {
                            stack.extend(adj[j].iter().map(|a| a.0));
                        }
                    }
                }
                if cyclic {
                    label = combine(label, 1);
                }
            }
            labels.push(label);
            *result.entry(label).or_insert(0) += 1;
        }
        let mut env = vec![BTreeSet::new(); n];
        let mut seen = BTreeSet::new();
        let mut dead = vec![false; n];
        for layer in 0..radius {
            let mut next = vec![0; n];
            let mut expanded = env.clone();
            let mut candidates = Vec::new();
            for i in 0..n {
                if dead[i] || adj[i].is_empty() {
                    continue;
                }
                let mut neighborhood = Vec::new();
                for &(j, edge, b) in &adj[i] {
                    expanded[i].insert(edge);
                    expanded[i].extend(&env[j]);
                    neighborhood.push((b, labels[j]));
                }
                neighborhood.sort_unstable();
                next[i] = neighborhood
                    .into_iter()
                    .fold(combine(layer, labels[i]), |h, (b, l)| {
                        combine(h, combine(combine(0, b), l))
                    });
                candidates.push((expanded[i].clone(), next[i], i));
            }
            if candidates.is_empty() {
                break;
            }
            candidates.sort();
            for (edges, id, i) in candidates {
                if seen.insert(edges) {
                    *result.entry(id).or_insert(0) += 1;
                } else {
                    dead[i] = true;
                }
            }
            env = expanded;
            labels = next;
        }
        Ok(result)
    }
}
