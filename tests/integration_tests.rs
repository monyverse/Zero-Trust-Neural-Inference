use anyhow::Result;
use zerotrust::{
    crypto::{
        field::F,
        shares::{shamir_split, shamir_reconstruct, additive_split, additive_reconstruct},
        triples::TripleSource,
    },
    inference::{
        tensor::Tensor,
        ops::SecureOps,
        runner::run_inference,
    },
    network::{
        keys::{generate_and_write, load_key},
        coordinator::{Coordinator, Provider, ProviderId, ProviderStatus},
        transport::{MockTransport, Transport, PeerId},
    },
    economics::{
        payments::{PaymentProcessor, Payment, PaymentStatus},
        stake::{StakeManager, Stake, StakeStatus},
    },
};
use rand::rngs::StdRng;
use rand::SeedableRng;
use tempfile::NamedTempFile;

#[test]
fn test_crypto_integration_secret_sharing_with_computation() {
    let mut rng = StdRng::seed_from_u64(12345);
    
    // Create a secret and split it
    let secret = F::new(42);
    let n = 5;
    let k = 3;
    
    let shares = shamir_split(secret, n, k, &mut rng);
    
    // Use only k shares to reconstruct
    let reconstructed = shamir_reconstruct(&shares[0..k]);
    assert_eq!(reconstructed, secret);
    
    // Test additive sharing too
    let additive_shares = additive_split(secret, n, &mut rng);
    let additive_reconstructed = additive_reconstruct(&additive_shares.parts);
    assert_eq!(additive_reconstructed, secret);
}

#[test]
fn test_mpc_computation_pipeline() {
    let mut triples = TripleSource::new();
    
    // Create two tensors and perform secure operations
    let a = Tensor::from_data(vec![F::new(2), F::new(3), F::new(4), F::new(5)], 2, 2);
    let b = Tensor::from_data(vec![F::new(6), F::new(7), F::new(8), F::new(9)], 2, 2);
    
    // Test secure addition
    let sum = SecureOps::add(&a, &b);
    assert_eq!(sum.get(0, 0), F::new(8));  // 2 + 6
    assert_eq!(sum.get(1, 1), F::new(14)); // 5 + 9
    
    // Test secure multiplication
    let product = SecureOps::mul(&a, &b, &mut triples);
    assert_eq!(product.get(0, 0), F::new(12)); // 2 * 6
    assert_eq!(product.get(1, 1), F::new(45)); // 5 * 9
    
    // Test matrix multiplication
    let matmul_result = SecureOps::matmul(&a, &b, &mut triples);
    // [2 3] [6 7]   [2*6+3*8  2*7+3*9]   [36 41]
    // [4 5] [8 9] = [4*6+5*8  4*7+5*9] = [64 73]
    assert_eq!(matmul_result.get(0, 0), F::new(36));
    assert_eq!(matmul_result.get(0, 1), F::new(41));
    assert_eq!(matmul_result.get(1, 0), F::new(64));
    assert_eq!(matmul_result.get(1, 1), F::new(73));
}

#[tokio::test]
async fn test_inference_workflow() -> Result<()> {
    // Test the full inference workflow (though currently it's mostly a stub)
    let result = run_inference(
        "test-model".to_string(),
        "What is 2+2?".to_string(),
        3,
        2,
    ).await;
    
    assert!(result.is_ok());
    Ok(())
}

#[test]
fn test_key_management_integration() -> Result<()> {
    let temp_file = NamedTempFile::new().unwrap();
    let path = temp_file.path().to_str().unwrap();
    
    // Generate and save a key
    generate_and_write(path)?;
    
    // Load the key back
    let _key = load_key(path)?;
    
    // Verify file exists and has correct size
    let metadata = std::fs::metadata(path)?;
    assert_eq!(metadata.len(), 32); // Ed25519 key size
    
    Ok(())
}

#[test]
fn test_provider_coordination_integration() {
    let mut coordinator = Coordinator::new();
    let mut stake_manager = StakeManager::new(1000);
    
    // Add providers with stakes
    for i in 1..=5 {
        let provider_id = ProviderId::new(format!("provider{}", i));
        let provider = Provider {
            id: provider_id.clone(),
            stake: 1500,
            status: ProviderStatus::Active,
        };
        
        coordinator.add_provider(provider);
        stake_manager.add_stake(provider_id.0, 1500).unwrap();
    }
    
    // Select providers for computation
    let selected = coordinator.select_providers(3).unwrap();
    assert_eq!(selected.len(), 3);
    
    // Verify all selected providers are qualified
    for provider in selected {
        assert!(stake_manager.is_provider_qualified(&provider.id.0));
    }
    
    // Test stake slashing
    stake_manager.slash_stake("provider1", 600).unwrap();
    assert!(!stake_manager.is_provider_qualified("provider1"));
}

#[test]
fn test_payment_system_integration() {
    let mut payment_processor = PaymentProcessor::new();
    
    // Set up accounts
    payment_processor.add_account("client".to_string(), 10000);
    payment_processor.add_account("provider1".to_string(), 0);
    payment_processor.add_account("provider2".to_string(), 0);
    payment_processor.add_account("provider3".to_string(), 0);
    
    // Simulate payments for inference computation
    let providers = vec!["provider1", "provider2", "provider3"];
    let payment_per_provider = 100;
    
    for (i, provider) in providers.iter().enumerate() {
        let payment = Payment {
            id: format!("payment_{}", i),
            from: "client".to_string(),
            to: provider.to_string(),
            amount: payment_per_provider,
            status: PaymentStatus::Pending,
        };
        
        payment_processor.process_payment(payment).unwrap();
    }
    
    // Verify final balances
    assert_eq!(payment_processor.get_balance("client").unwrap(), 9700); // 10000 - 3*100
    assert_eq!(payment_processor.get_balance("provider1").unwrap(), 100);
    assert_eq!(payment_processor.get_balance("provider2").unwrap(), 100);
    assert_eq!(payment_processor.get_balance("provider3").unwrap(), 100);
}

#[test]
fn test_transport_mock_integration() {
    let transport = MockTransport::new();
    
    // Simulate message passing between providers
    let providers = vec!["provider1", "provider2", "provider3"];
    
    for (i, provider) in providers.iter().enumerate() {
        let peer = PeerId::new(provider.to_string());
        let message = format!("computation_share_{}", i).into_bytes();
        
        transport.send(peer, message).unwrap();
    }
    
    // Verify all messages were sent
    let sent_messages = transport.sent_messages.lock().unwrap();
    assert_eq!(sent_messages.len(), 3);
    
    for (i, (peer, message)) in sent_messages.iter().enumerate() {
        assert_eq!(peer.as_str(), format!("provider{}", i + 1));
        assert_eq!(message, &format!("computation_share_{}", i).into_bytes());
    }
}

#[test]
fn test_end_to_end_mpc_simulation() {
    // Simulate a complete MPC workflow
    let mut rng = StdRng::seed_from_u64(42);
    let mut triples = TripleSource::new();
    
    // 1. Set up providers and coordination
    let mut coordinator = Coordinator::new();
    let providers = vec!["provider1", "provider2", "provider3"];
    
    for provider in &providers {
        coordinator.add_provider(Provider {
            id: ProviderId::new(provider.to_string()),
            stake: 2000,
            status: ProviderStatus::Active,
        });
    }
    
    let selected_providers = coordinator.select_providers(3).unwrap();
    assert_eq!(selected_providers.len(), 3);
    
    // 2. Simulate input sharing
    let input_value = F::new(123);
    let shares = shamir_split(input_value, 3, 2, &mut rng);
    assert_eq!(shares.len(), 3);
    
    // 3. Simulate computation on shares (simplified)
    let computation_input = Tensor::from_data(vec![input_value], 1, 1);
    let weight = Tensor::from_data(vec![F::new(2)], 1, 1);
    
    let result = SecureOps::mul(&computation_input, &weight, &mut triples);
    assert_eq!(result.get(0, 0), F::new(246)); // 123 * 2
    
    // 4. Simulate result reconstruction
    let reconstructed = shamir_reconstruct(&shares[0..2]);
    assert_eq!(reconstructed, input_value);
    
    // 5. Payment settlement
    let mut payment_processor = PaymentProcessor::new();
    payment_processor.add_account("client".to_string(), 1000);
    
    for (i, provider) in selected_providers.iter().enumerate() {
        let payment = Payment {
            id: format!("computation_payment_{}", i),
            from: "client".to_string(),
            to: provider.id.0.clone(),
            amount: 50,
            status: PaymentStatus::Pending,
        };
        
        payment_processor.process_payment(payment).unwrap();
    }
    
    assert_eq!(payment_processor.get_balance("client").unwrap(), 850); // 1000 - 3*50
}

#[test]
fn test_security_properties() {
    // Test that individual shares don't reveal the secret
    let mut rng = StdRng::seed_from_u64(999);
    let secret = F::new(12345);
    let shares = shamir_split(secret, 5, 3, &mut rng);
    
    // Any individual share should not reveal information about the secret
    // (This is a simplified test - in practice, you'd use statistical tests)
    for share in &shares[0..2] { // k-1 shares
        assert_ne!(share.y, secret);
    }
    
    // But k shares should reconstruct the secret perfectly
    let reconstructed = shamir_reconstruct(&shares[0..3]);
    assert_eq!(reconstructed, secret);
}

#[test]
fn test_fault_tolerance() {
    let mut coordinator = Coordinator::new();
    
    // Add providers with different statuses
    coordinator.add_provider(Provider {
        id: ProviderId::new("provider1".to_string()),
        stake: 2000,
        status: ProviderStatus::Active,
    });
    
    coordinator.add_provider(Provider {
        id: ProviderId::new("provider2".to_string()),
        stake: 2000,
        status: ProviderStatus::Inactive, // Faulty provider
    });
    
    coordinator.add_provider(Provider {
        id: ProviderId::new("provider3".to_string()),
        stake: 2000,
        status: ProviderStatus::Active,
    });
    
    coordinator.add_provider(Provider {
        id: ProviderId::new("provider4".to_string()),
        stake: 2000,
        status: ProviderStatus::Active,
    });
    
    // Should only select active providers
    let selected = coordinator.select_providers(3).unwrap();
    assert_eq!(selected.len(), 3);
    assert!(selected.iter().all(|p| p.status == ProviderStatus::Active));
    assert!(selected.iter().all(|p| p.id.0 != "provider2"));
}