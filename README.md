# fabric_source

## Project Title
fabric_source

## Project Description
fabric_source is a Soroban smart contract that brings end-to-end transparency
to the fashion supply chain. Every fabric roll is anchored on-chain as it
moves through three verifiable stages: a farm registers the fiber type and
country of origin, a mill records the post-processing weight and dye batch,
and a brand finally attaches the roll to a specific garment SKU and quantity.
A registered certifier can independently mark a roll as organic, so brands
can only advertise "100% organic" when the full farm-to-garment chain — plus
the certification — is publicly verifiable on Stellar.

## Project Vision
Our vision is a fashion industry where every garment can prove where its
fiber really came from. By anchoring origin, transformation, and certification
to a public ledger, fabric_source aims to eliminate greenwashing, fight
counterfeit "eco" claims, and give conscious consumers a one-tap answer to the
question "where did this shirt actually come from?". We believe Stellar's
low fees and fast finality make it the right backbone to bring provenance to
an industry that moves billions of rolls of fabric every year.

## Key Features
- **Farm-level fiber registration** capturing fiber type, country of origin,
  farm address, and a short certificate hash pointer.
- **Mill processing records** capturing the post-processing weight in grams
  and the dye batch identifier used at the mill.
- **Brand attachment step** linking the roll to a specific garment SKU and
  the quantity of garments produced.
- **Independent organic certification** where a certifier address can flag
  or revoke a roll as organic; brands should only claim "100% organic" when
  this flag is set.
- **`verify(roll_id)` step counter** returning 0-3 so consumers and auditors
  can quickly judge whether a roll is fully traced.
- **Authorization at every step** via Soroban `require_auth()` to ensure only
  the relevant farm, mill, brand, or certifier can write their stage.
- **Pure on-chain data model** with no off-chain dependency, so the contract
  is cheap to deploy, easy to audit, and works on Testnet out of the box.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** supply_chain dApp — see `contracts/fabric_source/src/lib.rs` for the full fabric_source business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CD3CC7LPI333ELODFH4WYN7KKRJC7OMCCEAJ5GFH4Y5GIBDRAON5KOEJ`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/5396647b39f6240228056418d097b666939214f9f050e21140e9b920ddc6cf0b`



## Future Scope
- **Multi-fiber blending** support: allow a single garment SKU to consume
  several rolls, with on-chain bill-of-materials.
- **IPFS document anchoring**: store full farm, mill, and dye certificates
  off-chain and keep only their content hashes on-chain for verifiability.
- **Certification revocation & dispute flow**: a multi-sig certifier council
  that can revoke a fraudulent organic flag and emit an on-chain dispute
  event consumers can read.
- **Consumer QR codes**: a tiny web page that takes a roll ID and renders
  the full `verify` + `is_organic` trail in plain language.
- **Sustainability scoring**: native token incentives for farms and mills
  that meet thresholds (e.g. low-water dye batches), paid out via Stellar
  payment operations to the registered addresses.
- **Brand-level analytics**: aggregated views of how many rolls a brand has
  sourced, what percentage are certified organic, and which countries of
  origin they rely on.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `fabric_source` (supply_chain)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
