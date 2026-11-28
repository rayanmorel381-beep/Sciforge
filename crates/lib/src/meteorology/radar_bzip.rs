//! Decoder for the non-randomized bzip2 streams used in Archive II chunks.
type Result<T> = std::result::Result<T, &'static str>;
struct Bits<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl Bits<'_> {
    fn get(&mut self, n: usize) -> Result<u32> {
        let mut v = 0;
        for _ in 0..n {
            let b = self.bytes.get(self.pos / 8).ok_or("short bzip2 stream")?;
            v = (v << 1) | u32::from((b >> (7 - self.pos % 8)) & 1);
            self.pos += 1;
        }
        Ok(v)
    }
}
struct Codes {
    levels: Vec<(u32, Vec<usize>)>,
}
impl Codes {
    fn read(bits: &mut Bits, alphabet: usize) -> Result<Self> {
        let mut lengths = Vec::new();
        let mut len = bits.get(5)? as i32;
        for _ in 0..alphabet {
            while bits.get(1)? != 0 {
                len += if bits.get(1)? == 0 { 1 } else { -1 };
                if !(1..=20).contains(&len) {
                    return Err("invalid Huffman length");
                }
            }
            if !(1..=20).contains(&len) {
                return Err("invalid Huffman length");
            }
            lengths.push(len);
        }
        let mut levels = Vec::new();
        let mut first = 0u32;
        for l in 1..=20 {
            let ids: Vec<_> = (0..alphabet).filter(|&i| lengths[i] == l).collect();
            let next = first + ids.len() as u32;
            if next > 1 << l {
                return Err("oversubscribed Huffman tree");
            }
            levels.push((first, ids));
            first = next << 1;
        }
        Ok(Self { levels })
    }
    fn symbol(&self, bits: &mut Bits) -> Result<usize> {
        let mut code = 0;
        for (first, ids) in &self.levels {
            code = (code << 1) | bits.get(1)?;
            if let Some(&id) = code.checked_sub(*first).and_then(|v| ids.get(v as usize)) {
                return Ok(id);
            }
        }
        Err("invalid Huffman symbol")
    }
}
pub(super) fn decode(data: &[u8], output: &mut Vec<u8>) -> Result<()> {
    if !data.starts_with(b"BZh") || !data.get(3).is_some_and(|c| (b'1'..=b'9').contains(c)) {
        return Err("invalid bzip2 header");
    }
    let limit = usize::from(data[3] - b'0') * 100000;
    let mut bits = Bits {
        bytes: &data[4..],
        pos: 0,
    };
    let mut combined = 0u32;
    loop {
        let marker = (bits.get(24)?, bits.get(24)?);
        let crc = bits.get(32)?;
        if marker == (0x177245, 0x385090) {
            return if crc == combined {
                Ok(())
            } else {
                Err("invalid bzip2 stream checksum")
            };
        }
        if marker != (0x314159, 0x265359) || bits.get(1)? != 0 {
            return Err("invalid or randomized bzip2 block");
        }
        let origin = bits.get(24)? as usize;
        let flags = bits.get(16)?;
        let mut mtf = Vec::new();
        for i in 0..16 {
            if flags & (1 << (15 - i)) != 0 {
                for j in 0..16 {
                    if bits.get(1)? != 0 {
                        mtf.push((16 * i + j) as u8);
                    }
                }
            }
        }
        if mtf.is_empty() {
            return Err("empty alphabet");
        }
        let end = mtf.len() + 1;
        let n = bits.get(3)? as usize;
        let ns = bits.get(15)? as usize;
        if !(2..=6).contains(&n) || !(1..=18002).contains(&ns) {
            return Err("invalid Huffman selectors");
        }
        let mut order: Vec<_> = (0..n).collect();
        let mut selector = Vec::new();
        for _ in 0..ns {
            let mut j = 0;
            while bits.get(1)? != 0 {
                j += 1;
                if j >= n {
                    return Err("invalid selector");
                }
            }
            let g = order.remove(j);
            order.insert(0, g);
            selector.push(g);
        }
        let tables = (0..n)
            .map(|_| Codes::read(&mut bits, end + 1))
            .collect::<Result<Vec<_>>>()?;
        let mut block = Vec::new();
        let (mut run, mut weight) = (0usize, 1usize);
        let mut symbols = 0;
        loop {
            let &g = selector.get(symbols / 50).ok_or("missing selector")?;
            symbols += 1;
            let s = tables[g].symbol(&mut bits)?;
            if s < 2 {
                run += (s + 1) * weight;
                weight *= 2;
                if run > limit {
                    return Err("run exceeds block");
                }
                continue;
            }
            if block.len() + run > limit {
                return Err("oversized bzip2 block");
            }
            block.resize(block.len() + run, mtf[0]);
            run = 0;
            weight = 1;
            if s == end {
                break;
            }
            if block.len() == limit {
                return Err("oversized bzip2 block");
            }
            let c = mtf.remove(s - 1);
            mtf.insert(0, c);
            block.push(c);
        }
        if origin >= block.len() {
            return Err("invalid BWT origin");
        }
        let mut starts = [0usize; 257];
        for &b in &block {
            starts[usize::from(b) + 1] += 1;
        }
        for i in 1..257 {
            starts[i] += starts[i - 1];
        }
        let mut next = vec![0usize; block.len()];
        for (i, &b) in block.iter().enumerate() {
            let slot = &mut starts[usize::from(b)];
            next[*slot] = i;
            *slot += 1;
        }
        let mut idx = origin;
        let mut count = 0;
        let mut last = 0;
        let mut checksum = !0u32;
        for _ in 0..block.len() {
            idx = next[idx];
            let ch = block[idx];
            let (value, copies) = if count == 4 {
                count = 0;
                (last, usize::from(ch))
            } else {
                count = if ch == last { count + 1 } else { 1 };
                last = ch;
                (ch, 1)
            };
            if output.len().saturating_add(copies) > 512 * 1024 * 1024 {
                return Err("archive exceeds decoded size limit");
            }
            for _ in 0..copies {
                output.push(value);
                checksum ^= u32::from(value) << 24;
                for _ in 0..8 {
                    checksum = (checksum << 1) ^ (0x04c11db7 & 0u32.wrapping_sub(checksum >> 31));
                }
            }
        }
        if count == 4 || !checksum != crc {
            return Err("invalid bzip2 block checksum");
        }
        combined = combined.rotate_left(1) ^ crc;
    }
}
