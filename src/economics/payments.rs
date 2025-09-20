use anyhow::Result;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PaymentError {
    #[error("insufficient balance: need {need}, have {have}")]
    InsufficientBalance { need: u64, have: u64 },
    #[error("account not found: {account}")]
    AccountNotFound { account: String },
    #[error("payment already processed: {payment_id}")]
    PaymentAlreadyProcessed { payment_id: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentStatus {
    Pending,
    Completed,
    Failed,
}

#[derive(Clone, Debug)]
pub struct Payment {
    pub id: String,
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub status: PaymentStatus,
}

pub struct PaymentProcessor {
    balances: HashMap<String, u64>,
    payments: HashMap<String, Payment>,
}

impl PaymentProcessor {
    pub fn new() -> Self {
        Self {
            balances: HashMap::new(),
            payments: HashMap::new(),
        }
    }
    
    pub fn add_account(&mut self, account: String, initial_balance: u64) {
        self.balances.insert(account, initial_balance);
    }
    
    pub fn get_balance(&self, account: &str) -> Result<u64, PaymentError> {
        self.balances.get(account)
            .copied()
            .ok_or_else(|| PaymentError::AccountNotFound { account: account.to_string() })
    }
    
    pub fn process_payment(&mut self, payment: Payment) -> Result<(), PaymentError> {
        if self.payments.contains_key(&payment.id) {
            return Err(PaymentError::PaymentAlreadyProcessed { payment_id: payment.id });
        }
        
        let from_balance = self.get_balance(&payment.from)?;
        
        if from_balance < payment.amount {
            return Err(PaymentError::InsufficientBalance { 
                need: payment.amount, 
                have: from_balance 
            });
        }
        
        // Deduct from sender
        self.balances.insert(payment.from.clone(), from_balance - payment.amount);
        
        // Add to receiver (create account if needed)
        let to_balance = self.balances.get(&payment.to).copied().unwrap_or(0);
        self.balances.insert(payment.to.clone(), to_balance + payment.amount);
        
        // Store completed payment
        let completed_payment = Payment {
            status: PaymentStatus::Completed,
            ..payment
        };
        self.payments.insert(completed_payment.id.clone(), completed_payment);
        
        Ok(())
    }
    
    pub fn get_payment(&self, payment_id: &str) -> Option<&Payment> {
        self.payments.get(payment_id)
    }
}

pub fn pay_on_delivery(amount: u64) -> Result<Payment, PaymentError> {
    // Create a payment for proof-of-computation delivery
    let payment = Payment {
        id: format!("payment_{}", rand::random::<u64>()),
        from: "client".to_string(),
        to: "provider".to_string(),
        amount,
        status: PaymentStatus::Pending,
    };
    Ok(payment)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_processor_new() {
        let processor = PaymentProcessor::new();
        assert_eq!(processor.balances.len(), 0);
        assert_eq!(processor.payments.len(), 0);
    }

    #[test]
    fn test_add_account() {
        let mut processor = PaymentProcessor::new();
        processor.add_account("alice".to_string(), 1000);
        
        assert_eq!(processor.get_balance("alice").unwrap(), 1000);
    }

    #[test]
    fn test_get_balance_nonexistent_account() {
        let processor = PaymentProcessor::new();
        let result = processor.get_balance("nonexistent");
        
        assert!(matches!(result, Err(PaymentError::AccountNotFound { .. })));
    }

    #[test]
    fn test_process_payment_success() {
        let mut processor = PaymentProcessor::new();
        processor.add_account("alice".to_string(), 1000);
        processor.add_account("bob".to_string(), 500);
        
        let payment = Payment {
            id: "pay1".to_string(),
            from: "alice".to_string(),
            to: "bob".to_string(),
            amount: 200,
            status: PaymentStatus::Pending,
        };
        
        let result = processor.process_payment(payment);
        assert!(result.is_ok());
        
        assert_eq!(processor.get_balance("alice").unwrap(), 800);
        assert_eq!(processor.get_balance("bob").unwrap(), 700);
        
        let stored_payment = processor.get_payment("pay1").unwrap();
        assert_eq!(stored_payment.status, PaymentStatus::Completed);
    }

    #[test]
    fn test_process_payment_insufficient_balance() {
        let mut processor = PaymentProcessor::new();
        processor.add_account("alice".to_string(), 100);
        
        let payment = Payment {
            id: "pay1".to_string(),
            from: "alice".to_string(),
            to: "bob".to_string(),
            amount: 200,
            status: PaymentStatus::Pending,
        };
        
        let result = processor.process_payment(payment);
        assert!(matches!(result, Err(PaymentError::InsufficientBalance { .. })));
        
        // Balance should be unchanged
        assert_eq!(processor.get_balance("alice").unwrap(), 100);
    }

    #[test]
    fn test_process_payment_to_new_account() {
        let mut processor = PaymentProcessor::new();
        processor.add_account("alice".to_string(), 1000);
        
        let payment = Payment {
            id: "pay1".to_string(),
            from: "alice".to_string(),
            to: "new_account".to_string(),
            amount: 300,
            status: PaymentStatus::Pending,
        };
        
        processor.process_payment(payment).unwrap();
        
        assert_eq!(processor.get_balance("alice").unwrap(), 700);
        assert_eq!(processor.get_balance("new_account").unwrap(), 300);
    }

    #[test]
    fn test_duplicate_payment() {
        let mut processor = PaymentProcessor::new();
        processor.add_account("alice".to_string(), 1000);
        
        let payment = Payment {
            id: "pay1".to_string(),
            from: "alice".to_string(),
            to: "bob".to_string(),
            amount: 200,
            status: PaymentStatus::Pending,
        };
        
        processor.process_payment(payment.clone()).unwrap();
        
        let result = processor.process_payment(payment);
        assert!(matches!(result, Err(PaymentError::PaymentAlreadyProcessed { .. })));
    }

    #[test]
    fn test_pay_on_delivery() {
        let payment = pay_on_delivery(500).unwrap();
        
        assert_eq!(payment.amount, 500);
        assert_eq!(payment.from, "client");
        assert_eq!(payment.to, "provider");
        assert_eq!(payment.status, PaymentStatus::Pending);
        assert!(!payment.id.is_empty());
    }

    #[test]
    fn test_payment_status_equality() {
        assert_eq!(PaymentStatus::Pending, PaymentStatus::Pending);
        assert_ne!(PaymentStatus::Pending, PaymentStatus::Completed);
    }

    #[test]
    fn test_payment_error_display() {
        let error = PaymentError::InsufficientBalance { need: 100, have: 50 };
        assert!(error.to_string().contains("insufficient balance"));
        assert!(error.to_string().contains("100"));
        assert!(error.to_string().contains("50"));
    }
}


