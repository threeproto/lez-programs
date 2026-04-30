# Account LEZ contract for Logos Chat

## Build & deploy

```bash
cargo risczero build --manifest-path contacts/methods/guest/Cargo.toml
# Pin ruint if you hit the rustc 1.88 vs 1.90 issue we saw on poe:
cargo update -p ruint --precise 1.17.2 --manifest-path contacts/methods/guest/Cargo.toml

spel inspect contacts/methods/guest/target/riscv32im-risc0-zkvm-elf/docker/contacts.bin

wallet deploy-program contacts/methods/guest/target/riscv32im-risc0-zkvm-elf/docker/contacts.bin
```

## Usage

```bash
# 1. Register: signing_pubkey is some 32-byte ed25519 verifying key you generated off-chain
spel --idl artifacts/contacts-idl.json --program <BIN> -- register \
  --signing-pubkey <hex-or-base58> \
  --user-account Public/<YOUR_ACCOUNT>

# 2. Add an installation (per-device pubkey)
spel --idl artifacts/contacts-idl.json --program <BIN> -- add-installation \
  --installation <hex-or-base58> \
  --user-account Public/<YOUR_ACCOUNT>

# 3. Revoke an installation
spel --idl artifacts/contacts-idl.json --program <BIN> -- revoke-installation \
  --installation <hex-or-base58> \
  --user-account Public/<YOUR_ACCOUNT>
```

Inspect account data:

```bash
spel pda contact_account --idl artifacts/contacts-idl.json -- --user-account-id Public/<X>
spel inspect <pda> --idl artifacts/contacts-idl.json --type ContactRecord
```

The contact_account is derivable by spel from the IDL's PDA seeds — you should not need to pass it explicitly, since the seed is account("user.id") which is already in the call.
