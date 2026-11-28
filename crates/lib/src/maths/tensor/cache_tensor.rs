pub struct CacheTensor<'a> {
    data: &'a mut [f64],
    capacity: usize,
    head: usize,
    len: usize,
    num_heads: usize,
    head_dim: usize,
}

impl<'a> CacheTensor<'a> {
    pub fn from_slice(
        data: &'a mut [f64],
        capacity: usize,
        num_heads: usize,
        head_dim: usize,
    ) -> Option<Self> {
        if capacity == 0 || num_heads == 0 || head_dim == 0 {
            return None;
        }
        let required = capacity.checked_mul(num_heads)?.checked_mul(head_dim)?;
        if data.len() < required {
            return None;
        }
        Some(Self {
            data,
            capacity,
            head: 0,
            len: 0,
            num_heads,
            head_dim,
        })
    }

    pub fn stride(&self) -> usize {
        self.num_heads.saturating_mul(self.head_dim)
    }

    pub fn push(&mut self, kv: &[f64]) -> bool {
        let s = self.stride();
        if kv.len() < s || self.head >= self.capacity {
            return false;
        }
        let off = self.head.saturating_mul(s);
        if off == usize::MAX {
            return false;
        }
        self.data[off..off + s].copy_from_slice(&kv[..s]);
        self.head = (self.head + 1) % self.capacity;
        self.len = self.len.saturating_add(1).min(self.capacity);
        true
    }

    pub fn used_tokens(&self) -> usize {
        self.len
    }

    pub fn is_full(&self) -> bool {
        self.len == self.capacity
    }

    pub fn token(&self, index: usize) -> Option<&[f64]> {
        if index >= self.len {
            return None;
        }
        let first = if self.len == self.capacity {
            self.head
        } else {
            0
        };
        let slot = (first + index) % self.capacity;
        let offset = slot.checked_mul(self.stride())?;
        Some(&self.data[offset..offset + self.stride()])
    }

    pub fn copy_tokens_into(&self, out: &mut [f64]) -> Option<usize> {
        let stride = self.stride();
        let needed = self.len.checked_mul(stride)?;

        if out.len() < needed {
            return None;
        }

        for index in 0..self.len {
            let token = self.token(index)?;
            out[index * stride..index * stride + stride].copy_from_slice(token);
        }

        Some(needed)
    }
}
