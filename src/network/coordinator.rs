#[derive(thiserror::Error, Debug)]
pub enum CoordError {
    #[error("not implemented")] NotImplemented,
    #[error("insufficient providers: need {need}, have {have}")] InsufficientProviders { need: usize, have: usize },
    #[error("provider not found: {id}")] ProviderNotFound { id: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProviderId(pub String);

impl ProviderId {
    pub fn new(id: String) -> Self {
        Self(id)
    }
}

#[derive(Clone, Debug)]
pub struct Provider {
    pub id: ProviderId,
    pub stake: u64,
    pub status: ProviderStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProviderStatus {
    Active,
    Inactive,
    Suspended,
}

pub struct Coordinator {
    providers: Vec<Provider>,
}

impl Coordinator {
    pub fn new() -> Self { 
        Self { 
            providers: Vec::new() 
        } 
    }
    
    pub fn add_provider(&mut self, provider: Provider) {
        self.providers.push(provider);
    }
    
    pub fn get_provider(&self, id: &ProviderId) -> Result<&Provider, CoordError> {
        self.providers.iter()
            .find(|p| p.id == *id)
            .ok_or_else(|| CoordError::ProviderNotFound { id: id.0.clone() })
    }
    
    pub fn select_providers(&self, count: usize) -> Result<Vec<&Provider>, CoordError> {
        let active_providers: Vec<&Provider> = self.providers.iter()
            .filter(|p| p.status == ProviderStatus::Active)
            .collect();
            
        if active_providers.len() < count {
            return Err(CoordError::InsufficientProviders { 
                need: count, 
                have: active_providers.len() 
            });
        }
        
        Ok(active_providers.into_iter().take(count).collect())
    }
    
    pub fn provider_count(&self) -> usize {
        self.providers.len()
    }
    
    pub fn active_provider_count(&self) -> usize {
        self.providers.iter()
            .filter(|p| p.status == ProviderStatus::Active)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinator_new() {
        let coord = Coordinator::new();
        assert_eq!(coord.provider_count(), 0);
        assert_eq!(coord.active_provider_count(), 0);
    }

    #[test]
    fn test_add_provider() {
        let mut coord = Coordinator::new();
        let provider = Provider {
            id: ProviderId::new("provider1".to_string()),
            stake: 1000,
            status: ProviderStatus::Active,
        };
        
        coord.add_provider(provider);
        assert_eq!(coord.provider_count(), 1);
        assert_eq!(coord.active_provider_count(), 1);
    }

    #[test]
    fn test_get_provider() {
        let mut coord = Coordinator::new();
        let provider_id = ProviderId::new("provider1".to_string());
        let provider = Provider {
            id: provider_id.clone(),
            stake: 1000,
            status: ProviderStatus::Active,
        };
        
        coord.add_provider(provider.clone());
        
        let found = coord.get_provider(&provider_id).unwrap();
        assert_eq!(found.id, provider_id);
        assert_eq!(found.stake, 1000);
    }

    #[test]
    fn test_get_nonexistent_provider() {
        let coord = Coordinator::new();
        let provider_id = ProviderId::new("nonexistent".to_string());
        
        let result = coord.get_provider(&provider_id);
        assert!(result.is_err());
        match result.unwrap_err() {
            CoordError::ProviderNotFound { id } => assert_eq!(id, "nonexistent"),
            _ => panic!("Expected ProviderNotFound error"),
        }
    }

    #[test]
    fn test_select_providers_sufficient() {
        let mut coord = Coordinator::new();
        
        for i in 1..=5 {
            coord.add_provider(Provider {
                id: ProviderId::new(format!("provider{}", i)),
                stake: 1000,
                status: ProviderStatus::Active,
            });
        }
        
        let selected = coord.select_providers(3).unwrap();
        assert_eq!(selected.len(), 3);
    }

    #[test]
    fn test_select_providers_insufficient() {
        let mut coord = Coordinator::new();
        
        coord.add_provider(Provider {
            id: ProviderId::new("provider1".to_string()),
            stake: 1000,
            status: ProviderStatus::Active,
        });
        
        let result = coord.select_providers(3);
        assert!(result.is_err());
        match result.unwrap_err() {
            CoordError::InsufficientProviders { need, have } => {
                assert_eq!(need, 3);
                assert_eq!(have, 1);
            },
            _ => panic!("Expected InsufficientProviders error"),
        }
    }

    #[test]
    fn test_select_providers_filters_inactive() {
        let mut coord = Coordinator::new();
        
        coord.add_provider(Provider {
            id: ProviderId::new("active1".to_string()),
            stake: 1000,
            status: ProviderStatus::Active,
        });
        
        coord.add_provider(Provider {
            id: ProviderId::new("inactive1".to_string()),
            stake: 1000,
            status: ProviderStatus::Inactive,
        });
        
        coord.add_provider(Provider {
            id: ProviderId::new("active2".to_string()),
            stake: 1000,
            status: ProviderStatus::Active,
        });
        
        assert_eq!(coord.provider_count(), 3);
        assert_eq!(coord.active_provider_count(), 2);
        
        let selected = coord.select_providers(2).unwrap();
        assert_eq!(selected.len(), 2);
        assert!(selected.iter().all(|p| p.status == ProviderStatus::Active));
    }

    #[test]
    fn test_provider_id_equality() {
        let id1 = ProviderId::new("provider1".to_string());
        let id2 = ProviderId::new("provider1".to_string());
        let id3 = ProviderId::new("provider2".to_string());
        
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_provider_status_equality() {
        assert_eq!(ProviderStatus::Active, ProviderStatus::Active);
        assert_ne!(ProviderStatus::Active, ProviderStatus::Inactive);
        assert_ne!(ProviderStatus::Inactive, ProviderStatus::Suspended);
    }
}


