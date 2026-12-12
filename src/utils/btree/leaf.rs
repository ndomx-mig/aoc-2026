#[derive(Debug, Clone)]
pub struct Leaf<T>
where
    T: Clone,
{
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub _index: usize,
    pub data: T,
}

impl<T> Leaf<T>
where
    T: Clone,
{
    pub fn root(data: T) -> Self {
        Self {
            parent: None,
            children: vec![],
            data,
            _index: 0,
        }
    }
}
