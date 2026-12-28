pub trait Matrix<T> {
    fn get(&self, x: i32, y: i32) -> Option<T>;
    fn find(&self, item: &T) -> Option<(i32, i32)>;
    fn getp(&self, point: &(i32, i32)) -> Option<T> {
        self.get(point.0, point.1)
    }
}

impl<T: Copy + PartialEq> Matrix<T> for Vec<Vec<T>> {
    fn get(&self, x: i32, y: i32) -> Option<T> {
        if y < 0 || y >= self.len() as i32 {
            return None;
        }
        let row = &self[y as usize];
        if x < 0 || x >= row.len() as i32 {
            return None;
        }
        Some(row[x as usize])
    }

    fn find(&self, item: &T) -> Option<(i32, i32)> {
        for (y, row) in self.iter().enumerate() {
            for (x, v) in row.iter().enumerate() {
                if v == item {
                    return Some((x as i32, y as i32));
                }
            }
        }
        None
    }
}
