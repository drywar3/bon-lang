#[derive(Debug, Clone)]
pub struct Allocator<T: std::fmt::Debug + Clone> {
    pool: Vec<T>,
}

impl<T: std::fmt::Debug + Clone> Allocator<T> {
    pub fn new() -> Self {
        Self { pool: Vec::new() }
    }

    pub fn alloc(&mut self, value: T) -> usize {
        let id = self.pool.len();
        self.pool.push(value);
        id
    }

    pub fn value(&self, id: usize) -> Option<&T> {
        self.pool.get(id)
    }
}
