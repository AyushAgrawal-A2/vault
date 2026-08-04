use {
    anchor_lang::{
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Address, Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    vault::{Vault, VAULT_SEED},
};

#[test]
fn test_vault() {
    let program_id = vault::id();
    let payer = Keypair::new();
    let owner = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/vault.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    let (vault_pda, vault_pda_bump) = Address::derive_program_address(
        &[VAULT_SEED.as_bytes(), owner.pubkey().as_ref()],
        &program_id,
    )
    .unwrap();

    // initializing a vault for an owner who did not sign is rejected
    let mut metas = vault::accounts::Initialize {
        payer: payer.pubkey(),
        owner: owner.pubkey(),
        vault_pda,
        system_program: system_program::id(),
    }
    .to_account_metas(None);
    for meta in metas.iter_mut() {
        if meta.pubkey == owner.pubkey() {
            meta.is_signer = false;
        }
    }
    let instruction =
        Instruction::new_with_bytes(program_id, &vault::instruction::Initialize {}.data(), metas);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer.insecure_clone()])
            .unwrap();
    assert!(svm.send_transaction(tx).is_err());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &vault::instruction::Initialize {}.data(),
        vault::accounts::Initialize {
            payer: payer.pubkey(),
            owner: owner.pubkey(),
            vault_pda,
            system_program: system_program::id(),
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(
        VersionedMessage::Legacy(msg),
        &[payer.insecure_clone(), owner.insecure_clone()],
    )
    .unwrap();
    svm.send_transaction(tx).unwrap();
    let vault_account = svm.get_account(&vault_pda).unwrap();
    let vault_data = Vault::try_deserialize(&mut vault_account.data.as_slice()).unwrap();
    assert_eq!(vault_data.bump, vault_pda_bump);

    let deposit_amount = 500_000_000;
    let prev_vault_balance = svm.get_account(&vault_pda).unwrap().lamports;
    let instruction = Instruction::new_with_bytes(
        program_id,
        &vault::instruction::Deposit {
            amount: deposit_amount,
        }
        .data(),
        vault::accounts::Deposit {
            payer: payer.pubkey(),
            owner: owner.pubkey(),
            vault_pda,
            system_program: system_program::id(),
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer.insecure_clone()])
            .unwrap();
    svm.send_transaction(tx).unwrap();
    let vault_account = svm.get_account(&vault_pda).unwrap();
    assert_eq!(vault_account.lamports, prev_vault_balance + deposit_amount);

    let withdraw_amount = 250_000_000;
    let prev_owner_balance = svm.get_account(&owner.pubkey()).unwrap().lamports;
    let instruction = Instruction::new_with_bytes(
        program_id,
        &vault::instruction::Withdraw {
            amount: withdraw_amount,
        }
        .data(),
        vault::accounts::Withdraw {
            owner: owner.pubkey(),
            vault_pda,
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&owner.pubkey()), &blockhash);
    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[owner.insecure_clone()])
            .unwrap();
    let res = svm.send_transaction(tx).unwrap();
    let owner_account = svm.get_account(&owner.pubkey()).unwrap();
    assert_eq!(
        owner_account.lamports,
        prev_owner_balance + withdraw_amount - res.fee
    );

    let prev_owner_balance = svm.get_account(&owner.pubkey()).unwrap().lamports;
    let prev_vault_balance = svm.get_account(&vault_pda).unwrap().lamports;
    let instruction = Instruction::new_with_bytes(
        program_id,
        &vault::instruction::Close {}.data(),
        vault::accounts::Close {
            owner: owner.pubkey(),
            vault_pda,
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&owner.pubkey()), &blockhash);
    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[owner.insecure_clone()])
            .unwrap();
    let res = svm.send_transaction(tx).unwrap();
    let vault_account = svm.get_account(&vault_pda);
    assert!(vault_account.is_none());
    let owner_account = svm.get_account(&owner.pubkey()).unwrap();
    assert_eq!(
        owner_account.lamports,
        prev_owner_balance + prev_vault_balance - res.fee
    );
}
