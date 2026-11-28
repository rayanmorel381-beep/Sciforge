//! D8 drainage on a rectangular row-major elevation grid. Strictly downhill
//! routing: pits and flats without a lower neighbor are local outlets. Equal
//! slopes choose the first neighbor in row-major order. No depression filling.
pub struct Drainage {
    downstream: Vec<Option<usize>>,
    cells: Vec<usize>,
    cell_area: f64,
}
impl Drainage {
    pub fn from_elevations(
        rows: usize,
        cols: usize,
        height: &[f64],
        dx: f64,
        dy: f64,
    ) -> Result<Self, &'static str> {
        let n = rows.checked_mul(cols).ok_or("grid size overflow")?;
        if n == 0
            || height.len() != n
            || height.iter().any(|v| !v.is_finite())
            || !(dx > 0. && dy > 0. && (dx * dy).is_finite() && dx * dy > 0.)
        {
            return Err("invalid elevation grid or spacing");
        }
        let mut downstream = vec![None; n];
        let mut incoming = vec![0usize; n];
        for i in 0..n {
            let (r, c) = (i / cols, i % cols);
            let mut best = 0.;
            for rr in r.saturating_sub(1)..=(r + 1).min(rows - 1) {
                for cc in c.saturating_sub(1)..=(c + 1).min(cols - 1) {
                    let j = rr * cols + cc;
                    if height[j] >= height[i] {
                        continue;
                    }
                    let distance = if rr == r {
                        dx
                    } else if cc == c {
                        dy
                    } else {
                        dx.hypot(dy)
                    };
                    let slope = (height[i] - height[j]) / distance;
                    if slope > best {
                        best = slope;
                        downstream[i] = Some(j);
                    }
                }
            }
            if let Some(j) = downstream[i] {
                incoming[j] += 1;
            }
        }
        let mut queue: Vec<_> = (0..n).filter(|&i| incoming[i] == 0).collect();
        let mut cells = vec![1; n];
        while let Some(i) = queue.pop() {
            if let Some(j) = downstream[i] {
                cells[j] += cells[i];
                incoming[j] -= 1;
                if incoming[j] == 0 {
                    queue.push(j);
                }
            }
        }
        Ok(Self {
            downstream,
            cells,
            cell_area: dx * dy,
        })
    }
    pub fn downstream(&self) -> &[Option<usize>] {
        &self.downstream
    }
    /// Includes the cell itself.
    pub fn accumulated_cells(&self) -> &[usize] {
        &self.cells
    }
    pub fn drainage_area(&self, index: usize) -> Option<f64> {
        self.cells.get(index).map(|n| *n as f64 * self.cell_area)
    }
    /// Mask of cells draining through the selected cell, including that cell.
    pub fn watershed(&self, outlet: usize) -> Option<Vec<bool>> {
        if outlet >= self.cells.len() {
            return None;
        }
        let mut mask = vec![false; self.cells.len()];
        mask[outlet] = true;
        // A receiver has strictly greater accumulation than any immediate donor.
        let mut order: Vec<_> = (0..mask.len()).collect();
        order.sort_unstable_by_key(|&i| std::cmp::Reverse(self.cells[i]));
        for i in order {
            if let Some(j) = self.downstream[i] {
                mask[i] |= mask[j];
            }
        }
        Some(mask)
    }
}

/// Priority-flood fill with open outer boundaries. Flat cells retain a route
/// to their spill point through the flood parent tree.
pub fn fill_and_route(
    rows: usize,
    cols: usize,
    heights: &[f64],
    dx: f64,
    dy: f64,
) -> Result<(Vec<f64>, Drainage), &'static str> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut drainage = Drainage::from_elevations(rows, cols, heights, dx, dy)?;
    let mut filled = heights.to_vec();
    let mut seen = vec![false; filled.len()];
    let mut queue = BinaryHeap::new();
    // Sort finite IEEE values by elevation, including negative elevations.
    let priority = |v: f64| {
        let bits = v.to_bits();
        if v.is_sign_negative() {
            !bits
        } else {
            bits ^ (1 << 63)
        }
    };
    for i in 0..filled.len() {
        let (r, c) = (i / cols, i % cols);
        if r == 0 || c == 0 || r + 1 == rows || c + 1 == cols {
            queue.push(Reverse((priority(filled[i]), i)));
            seen[i] = true;
        }
    }
    let mut parent = vec![None; filled.len()];
    while let Some(Reverse((_, i))) = queue.pop() {
        let (r, c) = (i / cols, i % cols);
        for rr in r.saturating_sub(1)..=(r + 1).min(rows - 1) {
            for cc in c.saturating_sub(1)..=(c + 1).min(cols - 1) {
                let j = rr * cols + cc;
                if seen[j] {
                    continue;
                }
                seen[j] = true;
                filled[j] = filled[j].max(filled[i]);
                parent[j] = Some(i);
                queue.push(Reverse((priority(filled[j]), j)));
            }
        }
    }
    let steep = Drainage::from_elevations(rows, cols, &filled, dx, dy)?;
    drainage.downstream = steep
        .downstream
        .iter()
        .zip(parent)
        .map(|(s, p)| p.and_then(|fallback| s.or(Some(fallback))))
        .collect();
    let mut donors = vec![0; filled.len()];
    for &j in drainage.downstream.iter().flatten() {
        donors[j] += 1;
    }
    let mut leaves: Vec<_> = (0..filled.len()).filter(|&i| donors[i] == 0).collect();
    drainage.cells.fill(1);
    while let Some(i) = leaves.pop() {
        if let Some(j) = drainage.downstream[i] {
            drainage.cells[j] += drainage.cells[i];
            donors[j] -= 1;
            if donors[j] == 0 {
                leaves.push(j);
            }
        }
    }
    Ok((filled, drainage))
}
