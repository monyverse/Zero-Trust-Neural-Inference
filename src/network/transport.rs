use anyhow::Result;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerId(pub String);

impl PeerId {
    pub fn new(id: String) -> Self {
        Self(id)
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(thiserror::Error, Debug)]
pub enum TransportError {
    #[error("not implemented")] NotImplemented,
}

pub trait Transport: Send + Sync {
    fn send(&self, _peer: PeerId, _bytes: Vec<u8>) -> Result<(), TransportError> { Err(TransportError::NotImplemented) }
}

pub struct MockTransport {
    pub sent_messages: std::sync::Mutex<Vec<(PeerId, Vec<u8>)>>,
}

impl MockTransport {
    pub fn new() -> Self {
        Self {
            sent_messages: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl Transport for MockTransport {
    fn send(&self, peer: PeerId, bytes: Vec<u8>) -> Result<(), TransportError> {
        let mut messages = self.sent_messages.lock().unwrap();
        messages.push((peer, bytes));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_peer_id_creation() {
        let id = "peer123".to_string();
        let peer_id = PeerId::new(id.clone());
        assert_eq!(peer_id.as_str(), "peer123");
        assert_eq!(peer_id.0, id);
    }

    #[test]
    fn test_peer_id_equality() {
        let peer1 = PeerId::new("peer1".to_string());
        let peer2 = PeerId::new("peer1".to_string());
        let peer3 = PeerId::new("peer2".to_string());
        
        assert_eq!(peer1, peer2);
        assert_ne!(peer1, peer3);
    }

    #[test]
    fn test_mock_transport_send() {
        let transport = MockTransport::new();
        let peer = PeerId::new("peer1".to_string());
        let message = b"hello world".to_vec();
        
        let result = transport.send(peer.clone(), message.clone());
        assert!(result.is_ok());
        
        let sent = transport.sent_messages.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, peer);
        assert_eq!(sent[0].1, message);
    }

    #[test]
    fn test_mock_transport_multiple_sends() {
        let transport = MockTransport::new();
        let peer1 = PeerId::new("peer1".to_string());
        let peer2 = PeerId::new("peer2".to_string());
        let msg1 = b"message1".to_vec();
        let msg2 = b"message2".to_vec();
        
        transport.send(peer1.clone(), msg1.clone()).unwrap();
        transport.send(peer2.clone(), msg2.clone()).unwrap();
        
        let sent = transport.sent_messages.lock().unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0], (peer1, msg1));
        assert_eq!(sent[1], (peer2, msg2));
    }

    #[test]
    fn test_transport_error_display() {
        let error = TransportError::NotImplemented;
        assert_eq!(error.to_string(), "not implemented");
    }
}


