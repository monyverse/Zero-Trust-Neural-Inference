#[derive(thiserror::Error, Debug)]
pub enum CoordError {
    #[error("not implemented")] NotImplemented,
}

pub struct Coordinator;

impl Coordinator {
    pub fn new() -> Self { Self }
}


