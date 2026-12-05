pub struct PascalsTriangle {
    rows: Vec<Vec<u32>>,
}

impl PascalsTriangle {
    pub fn new(row_count: u32) -> Self {
        let mut triangle: Vec<Vec<u32>> = Vec::new();
        for row_index in 0..row_count {
            let mut row: Vec<u32> = Vec::with_capacity((row_index + 1) as usize);
            for col_index in 0..=row_index {
                if col_index == 0 || col_index == row_index {
                    row.push(1);
                } else {
                    let prev_row = &triangle[row_index as usize - 1];
                    let value = prev_row[col_index as usize - 1] + prev_row[col_index as usize];
                    row.push(value);
                }
            }
            triangle.push(row);
        }
        PascalsTriangle { rows: triangle }
    }

    pub fn rows(&self) -> Vec<Vec<u32>> {
        self.rows.clone()
    }
}
