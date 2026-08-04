# vault

Per-wallet native-SOL vault. The account's lamport balance *is* the vault balance — the only
stored state is the PDA bump — and the interesting part is the permission split: opening a vault
requires the owner's signature (a separate payer may fund the rent), anyone may deposit into an
existing vault, and only the owner can take lamports out.

Anchor program, anchor-lang `1.0.2` in Cargo.toml (lockfile resolves `1.1.2`), LiteSVM `0.10.0`
for tests. Program ID: `Y1B5QYuHdGJfGBJ4P1HVFyTFao85aYXTYHhUo6Bnfc7`.

Vault PDA: `["vault", owner]` — one vault per owner. The seeds are the access control: `withdraw`
and `close` require `owner` as a signer and derive the PDA from that same key, so no authority
field is stored.

## Instructions

| Instruction        | Signer   | Accounts                                        | Behavior |
|--------------------|----------|-------------------------------------------------|----------|
| `initialize`       | payer + owner | payer (mut), owner (signer), vault_pda (init), system_program | The owner consents by signing; the payer funds the rent, so a service can sponsor account creation but never open a vault on someone's behalf |
| `deposit(amount)`  | payer    | payer (mut), owner, vault_pda (mut), system_program | Permissionless; system-transfer CPI payer → vault |
| `withdraw(amount)` | owner    | owner (mut), vault_pda (mut)                    | `amount = 0` means withdraw everything above the rent floor |
| `close`            | owner    | owner (mut), vault_pda (mut, `close = owner`)   | Full refund — deposits plus rent — to the owner |

State: `Vault { bump: u8 }`, `space = 8 + 1 = 9` bytes.

## Mechanics worth noting

- Deposits arrive by system-transfer CPI (a PDA with data can *receive* lamports that way), but
  withdrawals mutate lamports directly with `sub_lamports`/`add_lamports` — a program-owned
  account with data cannot be the `from` side of a system transfer.
- `withdraw` keeps the account rent-exempt: `max_withdrawable = lamports − minimum_balance(9)`,
  computed with `checked_sub` so a drained account errors (`InsufficientFunds`) instead of
  wrapping. After the withdraw-all substitution, `amount > 0` is required, so withdraw-all on an
  empty vault fails loudly rather than no-oping. Reclaiming the rent floor itself is what `close`
  is for.

## Validation

`seeds`/`bump = vault_pda.bump` on every instruction touching the vault; Anchor's
`Account<Vault>` adds the program-owner and discriminator checks; `init` prevents
re-initialization; the owner signs `initialize`, `withdraw`, and `close`, so nobody can create,
squat, or drain a vault for a key they don't hold. `deposit` is permissionless by design —
pushing lamports into a vault only its owner can withdraw from.

## Scope

Authority is all-or-nothing: whoever holds the owner key controls the whole vault.

## Build and test

```bash
cargo build-sbf --manifest-path programs/vault/Cargo.toml   # produces target/deploy/vault.so, which the test embeds
cargo test
```

`anchor build` resolves anchor-cli `1.0.2` from the Cargo.toml pin; with that CLI installed
(`avm install 1.0.2`) it is equivalent.

`programs/vault/tests/test_vault.rs` runs the full lifecycle in LiteSVM with distinct payer and
owner keypairs, asserting balances to the lamport (including tx fees): an initialize without the
owner's signature rejected, then initialize, deposit, partial withdraw, and close.
