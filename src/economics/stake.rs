use anyhow::Result;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH, Duration};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum StakeError {
    #[error("insufficient stake: need {need}, have {have}")]
    InsufficientStake { need: u64, have: u64 },
    #[error("provider not found: {provider}")]
    ProviderNotFound { provider: String },
    #[error("stake already locked for provider: {provider}")]
    StakeAlreadyLocked { provider: String },
    #[error("stake is locked until {unlock_time}")]
    StakeLocked { unlock_time: u64 },
    #[error("no stake found for provider: {provider}")]
    NoStakeFound { provider: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum StakeStatus {
    Active,
    Locked { until: u64 },
    Slashed { amount: u64 },
}

#[derive(Clone, Debug)]
pub struct Stake {
    pub provider: String,
    pub amount: u64,
    pub status: StakeStatus,
    pub locked_at: u64,
}

pub struct StakeManager {
    stakes: HashMap<String, Stake>,
    minimum_stake: u64,
}

impl StakeManager {
    pub fn new(minimum_stake: u64) -> Self {
        Self {
            stakes: HashMap::new(),
            minimum_stake,
        }
    }
    
    pub fn add_stake(&mut self, provider: String, amount: u64) -> Result<(), StakeError> {
        if amount < self.minimum_stake {
            return Err(StakeError::InsufficientStake {
                need: self.minimum_stake,
                have: amount,
            });
        }
        
        if self.stakes.contains_key(&provider) {
            return Err(StakeError::StakeAlreadyLocked { provider });
        }
        
        let stake = Stake {
            provider: provider.clone(),
            amount,
            status: StakeStatus::Active,
            locked_at: current_timestamp(),
        };
        
        self.stakes.insert(provider, stake);
        Ok(())
    }
    
    pub fn get_stake(&self, provider: &str) -> Result<&Stake, StakeError> {
        self.stakes.get(provider)
            .ok_or_else(|| StakeError::ProviderNotFound { provider: provider.to_string() })
    }
    
    pub fn lock_stake(&mut self, provider: &str, lock_duration_secs: u64) -> Result<(), StakeError> {
        let stake = self.stakes.get_mut(provider)
            .ok_or_else(|| StakeError::ProviderNotFound { provider: provider.to_string() })?;
        
        let unlock_time = current_timestamp() + lock_duration_secs;
        stake.status = StakeStatus::Locked { until: unlock_time };
        
        Ok(())
    }
    
    pub fn unlock_stake(&mut self, provider: &str) -> Result<(), StakeError> {
        let stake = self.stakes.get_mut(provider)
            .ok_or_else(|| StakeError::ProviderNotFound { provider: provider.to_string() })?;
        
        match stake.status {
            StakeStatus::Locked { until } => {
                if current_timestamp() < until {
                    return Err(StakeError::StakeLocked { unlock_time: until });
                }
                stake.status = StakeStatus::Active;
                Ok(())
            }
            _ => Ok(()), // Already unlocked
        }
    }
    
    pub fn slash_stake(&mut self, provider: &str, slash_amount: u64) -> Result<(), StakeError> {
        let stake = self.stakes.get_mut(provider)
            .ok_or_else(|| StakeError::ProviderNotFound { provider: provider.to_string() })?;
        
        let actual_slash = slash_amount.min(stake.amount);
        stake.amount -= actual_slash;
        stake.status = StakeStatus::Slashed { amount: actual_slash };
        
        Ok(())
    }
    
    pub fn withdraw_stake(&mut self, provider: &str) -> Result<u64, StakeError> {
        let stake = self.stakes.get(provider)
            .ok_or_else(|| StakeError::NoStakeFound { provider: provider.to_string() })?;
        
        match stake.status {
            StakeStatus::Locked { until } => {
                if current_timestamp() < until {
                    return Err(StakeError::StakeLocked { unlock_time: until });
                }
            }
            _ => {}
        }
        
        let amount = stake.amount;
        self.stakes.remove(provider);
        Ok(amount)
    }
    
    pub fn is_provider_qualified(&self, provider: &str) -> bool {
        if let Ok(stake) = self.get_stake(provider) {
            stake.amount >= self.minimum_stake && matches!(stake.status, StakeStatus::Active)
        } else {
            false
        }
    }
    
    pub fn total_staked(&self) -> u64 {
        self.stakes.values().map(|s| s.amount).sum()
    }
    
    pub fn provider_count(&self) -> usize {
        self.stakes.len()
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_secs()
}

pub fn lock_stake(provider: String, amount: u64) -> Result<Stake, StakeError> {
    // Create a locked stake for a provider
    let stake = Stake {
        provider,
        amount,
        status: StakeStatus::Locked { until: current_timestamp() + 3600 }, // 1 hour lock
        locked_at: current_timestamp(),
    };
    Ok(stake)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stake_manager_new() {
        let manager = StakeManager::new(1000);
        assert_eq!(manager.minimum_stake, 1000);
        assert_eq!(manager.provider_count(), 0);
        assert_eq!(manager.total_staked(), 0);
    }

    #[test]
    fn test_add_stake_success() {
        let mut manager = StakeManager::new(1000);
        let result = manager.add_stake("provider1".to_string(), 1500);
        
        assert!(result.is_ok());
        assert_eq!(manager.provider_count(), 1);
        assert_eq!(manager.total_staked(), 1500);
        
        let stake = manager.get_stake("provider1").unwrap();
        assert_eq!(stake.amount, 1500);
        assert_eq!(stake.status, StakeStatus::Active);
    }

    #[test]
    fn test_add_stake_insufficient() {
        let mut manager = StakeManager::new(1000);
        let result = manager.add_stake("provider1".to_string(), 500);
        
        assert!(matches!(result, Err(StakeError::InsufficientStake { .. })));
        assert_eq!(manager.provider_count(), 0);
    }

    #[test]
    fn test_add_stake_duplicate() {
        let mut manager = StakeManager::new(1000);
        manager.add_stake("provider1".to_string(), 1500).unwrap();
        
        let result = manager.add_stake("provider1".to_string(), 2000);
        assert!(matches!(result, Err(StakeError::StakeAlreadyLocked { .. })));
    }

    #[test]
    fn test_get_nonexistent_stake() {
        let manager = StakeManager::new(1000);
        let result = manager.get_stake("nonexistent");
        
        assert!(matches!(result, Err(StakeError::ProviderNotFound { .. })));
    }

    #[test]
    fn test_lock_and_unlock_stake() {
        let mut manager = StakeManager::new(1000);
        manager.add_stake("provider1".to_string(), 1500).unwrap();
        
        // Lock stake
        manager.lock_stake("provider1", 3600).unwrap();
        
        let stake = manager.get_stake("provider1").unwrap();
        assert!(matches!(stake.status, StakeStatus::Locked { .. }));
        
        // Try to unlock immediately (should fail)
        let result = manager.unlock_stake("provider1");
        assert!(matches!(result, Err(StakeError::StakeLocked { .. })));
    }

    #[test]
    fn test_slash_stake() {
        let mut manager = StakeManager::new(1000);
        manager.add_stake("provider1".to_string(), 1500).unwrap();
        
        manager.slash_stake("provider1", 300).unwrap();
        
        let stake = manager.get_stake("provider1").unwrap();
        assert_eq!(stake.amount, 1200);
        assert!(matches!(stake.status, StakeStatus::Slashed { amount: 300 }));
    }

    #[test]
    fn test_slash_stake_excessive_amount() {
        let mut manager = StakeManager::new(1000);
        manager.add_stake("provider1".to_string(), 1500).unwrap();
        
        // Try to slash more than available
        manager.slash_stake("provider1", 2000).unwrap();
        
        let stake = manager.get_stake("provider1").unwrap();
        assert_eq!(stake.amount, 0); // Slashed everything available
        assert!(matches!(stake.status, StakeStatus::Slashed { amount: 1500 }));
    }

    #[test]
    fn test_withdraw_stake() {
        let mut manager = StakeManager::new(1000);
        manager.add_stake("provider1".to_string(), 1500).unwrap();
        
        let withdrawn = manager.withdraw_stake("provider1").unwrap();
        
        assert_eq!(withdrawn, 1500);
        assert_eq!(manager.provider_count(), 0);
        assert_eq!(manager.total_staked(), 0);
    }

    #[test]
    fn test_is_provider_qualified() {
        let mut manager = StakeManager::new(1000);
        
        // No stake
        assert!(!manager.is_provider_qualified("provider1"));
        
        // Add sufficient stake
        manager.add_stake("provider1".to_string(), 1500).unwrap();
        assert!(manager.is_provider_qualified("provider1"));
        
        // Slash below minimum
        manager.slash_stake("provider1", 600).unwrap();
        assert!(!manager.is_provider_qualified("provider1"));
    }

    #[test]
    fn test_lock_stake_function() {
        let stake = lock_stake("provider1".to_string(), 2000).unwrap();
        
        assert_eq!(stake.provider, "provider1");
        assert_eq!(stake.amount, 2000);
        assert!(matches!(stake.status, StakeStatus::Locked { .. }));
    }

    #[test]
    fn test_stake_status_equality() {
        assert_eq!(StakeStatus::Active, StakeStatus::Active);
        assert_ne!(StakeStatus::Active, StakeStatus::Locked { until: 12345 });
        
        let slashed1 = StakeStatus::Slashed { amount: 100 };
        let slashed2 = StakeStatus::Slashed { amount: 100 };
        let slashed3 = StakeStatus::Slashed { amount: 200 };
        
        assert_eq!(slashed1, slashed2);
        assert_ne!(slashed1, slashed3);
    }

    #[test]
    fn test_stake_error_display() {
        let error = StakeError::InsufficientStake { need: 1000, have: 500 };
        assert!(error.to_string().contains("insufficient stake"));
        
        let error = StakeError::ProviderNotFound { provider: "test".to_string() };
        assert!(error.to_string().contains("provider not found"));
    }
}


