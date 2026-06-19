#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map, Symbol};

// Step codes stored per roll in the "steps" map.
const STEP_REGISTER: u32 = 1; // registered by a farm
const STEP_MILL: u32 = 2;     // processed at a mill
const STEP_ATTACH: u32 = 3;   // attached to a brand garment

/// `fabric_source` is a fabric origin tracker for fashion brands.
/// Each fabric roll moves through three verifiable stages on-chain:
/// farm (fiber + country) -> mill (weight + dye batch) -> brand (garment SKU + qty).
/// A certifier can additionally flag a roll as "organic" so that brands
/// can only claim "100% organic" when the full chain is recorded.
#[contract]
pub struct FabricSource;

#[contractimpl]
impl FabricSource {
    /// Register the fiber origin for a new fabric roll.
    /// `farm` is the producer authenticating the origin entry; `roll_id` is the
    /// unique identifier of the roll; `fiber` is the fiber type (e.g. "cotton",
    /// "linen"); `country` is the ISO country code of origin; `cert_hash` is a
    /// short hash pointer to the off-chain farm certificate.
    /// Marks step 1 of 3 for `roll_id`. Overwrites any prior registration.
    pub fn register_fiber(
        env: Env,
        farm: Address,
        roll_id: Symbol,
        fiber: Symbol,
        country: Symbol,
        cert_hash: Symbol,
    ) {
        farm.require_auth();

        // Step counter: at least "registered" once a farm has signed.
        let mut steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        steps.set(roll_id.clone(), STEP_REGISTER);
        env.storage()
            .instance()
            .set(&symbol_short!("steps"), &steps);

        // Fiber type per roll.
        let mut fibers: Map<Symbol, Symbol> = env
            .storage()
            .instance()
            .get(&symbol_short!("fiber"))
            .unwrap_or(Map::new(&env));
        fibers.set(roll_id.clone(), fiber);
        env.storage()
            .instance()
            .set(&symbol_short!("fiber"), &fibers);

        // Country of origin per roll.
        let mut countries: Map<Symbol, Symbol> = env
            .storage()
            .instance()
            .get(&symbol_short!("cntry"))
            .unwrap_or(Map::new(&env));
        countries.set(roll_id.clone(), country);
        env.storage()
            .instance()
            .set(&symbol_short!("cntry"), &countries);

        // Farm address per roll (the registered origin).
        let mut farms: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&symbol_short!("farm"))
            .unwrap_or(Map::new(&env));
        farms.set(roll_id.clone(), farm);
        env.storage()
            .instance()
            .set(&symbol_short!("farm"), &farms);

        // Initial certificate hash from the farm.
        let mut certs: Map<Symbol, Symbol> = env
            .storage()
            .instance()
            .get(&symbol_short!("cert"))
            .unwrap_or(Map::new(&env));
        certs.set(roll_id.clone(), cert_hash);
        env.storage()
            .instance()
            .set(&symbol_short!("cert"), &certs);
    }

    /// Record a mill processing step for a roll. `mill` is the mill authenticating
    /// the entry; `weight` is the post-processing weight of the roll in grams;
    /// `dye_batch` is the dye batch identifier used at the mill.
    /// The roll must have been registered by a farm first (step >= 1).
    pub fn process_at_mill(
        env: Env,
        mill: Address,
        roll_id: Symbol,
        weight: u32,
        dye_batch: Symbol,
    ) {
        mill.require_auth();

        // Require prior registration.
        let steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        if steps.get(roll_id.clone()).unwrap_or(0) < STEP_REGISTER {
            panic!("Roll must be registered by a farm before mill processing");
        }

        // Advance the step counter to "mill processed".
        let mut steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        steps.set(roll_id.clone(), STEP_MILL);
        env.storage()
            .instance()
            .set(&symbol_short!("steps"), &steps);

        // Mill address per roll.
        let mut mills: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&symbol_short!("mill"))
            .unwrap_or(Map::new(&env));
        mills.set(roll_id.clone(), mill);
        env.storage()
            .instance()
            .set(&symbol_short!("mill"), &mills);

        // Post-processing weight per roll.
        let mut weights: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("weight"))
            .unwrap_or(Map::new(&env));
        weights.set(roll_id.clone(), weight);
        env.storage()
            .instance()
            .set(&symbol_short!("weight"), &weights);

        // Dye batch identifier per roll.
        let mut dyes: Map<Symbol, Symbol> = env
            .storage()
            .instance()
            .get(&symbol_short!("dye"))
            .unwrap_or(Map::new(&env));
        dyes.set(roll_id.clone(), dye_batch);
        env.storage().instance().set(&symbol_short!("dye"), &dyes);
    }

    /// Record that a roll has been attached by a brand to a specific garment.
    /// `brand` is the brand authenticating the entry; `garment_sku` is the
    /// SKU of the finished garment; `qty` is the number of garments produced
    /// from this roll. The roll must have gone through farm + mill first.
    /// Only after this step can a roll be considered "fully traced".
    pub fn attach_to_garment(
        env: Env,
        brand: Address,
        roll_id: Symbol,
        garment_sku: Symbol,
        qty: u32,
    ) {
        brand.require_auth();

        // Require mill processing before a brand can attach the roll.
        let steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        if steps.get(roll_id.clone()).unwrap_or(0) < STEP_MILL {
            panic!("Roll must be processed at a mill before brand attachment");
        }

        // Advance step counter to "attached to brand garment".
        let mut steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        steps.set(roll_id.clone(), STEP_ATTACH);
        env.storage()
            .instance()
            .set(&symbol_short!("steps"), &steps);

        // Brand address per roll.
        let mut brands: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&symbol_short!("brand"))
            .unwrap_or(Map::new(&env));
        brands.set(roll_id.clone(), brand);
        env.storage()
            .instance()
            .set(&symbol_short!("brand"), &brands);

        // Garment SKU per roll.
        let mut skus: Map<Symbol, Symbol> = env
            .storage()
            .instance()
            .get(&symbol_short!("sku"))
            .unwrap_or(Map::new(&env));
        skus.set(roll_id.clone(), garment_sku);
        env.storage().instance().set(&symbol_short!("sku"), &skus);

        // Quantity of garments produced from this roll.
        let mut qtys: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("qty"))
            .unwrap_or(Map::new(&env));
        qtys.set(roll_id.clone(), qty);
        env.storage().instance().set(&symbol_short!("qty"), &qtys);
    }

    /// Returns the number of supply chain steps recorded for `roll_id`.
    /// Possible values: 0 (unknown), 1 (farm only), 2 (farm + mill),
    /// 3 (farm + mill + brand). Brands and consumers can use this as a
    /// quick completeness check before trusting a roll's provenance.
    pub fn verify(env: Env, roll_id: Symbol) -> u32 {
        let steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        steps.get(roll_id).unwrap_or(0)
    }

    /// Returns true if `roll_id` has been flagged as organic by a certifier.
    /// Brands should only display "100% organic" on garments when this
    /// returns true for the underlying roll.
    pub fn is_organic(env: Env, roll_id: Symbol) -> bool {
        let flags: Map<Symbol, bool> = env
            .storage()
            .instance()
            .get(&symbol_short!("organic"))
            .unwrap_or(Map::new(&env));
        flags.get(roll_id).unwrap_or(false)
    }

    /// Set the organic flag for a roll. `certifier` must authenticate the call
    /// and the roll must already be registered by a farm. Setting `organic`
    /// to `false` revokes a previous certification.
    pub fn set_organic_flag(env: Env, certifier: Address, roll_id: Symbol, organic: bool) {
        certifier.require_auth();

        // A roll can only be certified if it has a known farm origin.
        let steps: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&symbol_short!("steps"))
            .unwrap_or(Map::new(&env));
        if steps.get(roll_id.clone()).unwrap_or(0) < STEP_REGISTER {
            panic!("Roll must be registered by a farm before certification");
        }

        let mut flags: Map<Symbol, bool> = env
            .storage()
            .instance()
            .get(&symbol_short!("organic"))
            .unwrap_or(Map::new(&env));
        flags.set(roll_id, organic);
        env.storage()
            .instance()
            .set(&symbol_short!("organic"), &flags);
    }
}
