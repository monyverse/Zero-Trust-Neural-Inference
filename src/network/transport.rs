use anyhow::Result;

#[derive(Clone, Debug)]
pub struct PeerId(String);

#[derive(thiserror::Error, Debug)]
pub enum TransportError {
    #[error("not implemented")] NotImplemented,
}

pub trait Transport: Send + Sync {
    fn send(&self, _peer: PeerId, _bytes: Vec<u8>) -> Result<(), TransportError> { Err(TransportError::NotImplemented) }
}


