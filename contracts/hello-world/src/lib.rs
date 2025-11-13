#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Structure to track energy credits for each household
#[contracttype]
#[derive(Clone)]
pub struct EnergyAccount {
    pub owner: Address,
    pub credits: i64,      // Energy credits (positive = surplus, negative = deficit)
    pub total_bought: i64,  // Total credits bought
    pub total_sold: i64,    // Total credits sold
}

// Structure for energy trade offers
#[contracttype]
#[derive(Clone)]
pub struct TradeOffer {
    pub offer_id: u64,
    pub seller: Address,
    pub credits: i64,
    pub price_per_credit: i64,  // Price in stroops (1 XLM = 10,000,000 stroops)
    pub is_active: bool,
}

// Storage keys
const OFFER_COUNT: Symbol = symbol_short!("OFF_CNT");

// Mapping for accounts and offers
#[contracttype]
pub enum DataKey {
    Account(Address),
    Offer(u64),
}

#[contract]
pub struct EnergyTradingContract;

#[contractimpl]
impl EnergyTradingContract {
    
    // Function 1: Register a household and initialize their energy account
    pub fn register_household(env: Env, owner: Address) {
        owner.require_auth();
        
        let account = Self::get_account(env.clone(), owner.clone());
        
        // Check if already registered
        if account.credits != 0 || account.total_bought != 0 || account.total_sold != 0 {
            log!(&env, "Household already registered");
            panic!("Household already registered");
        }
        
        let new_account = EnergyAccount {
            owner: owner.clone(),
            credits: 0,
            total_bought: 0,
            total_sold: 0,
        };
        
        env.storage().persistent().set(&DataKey::Account(owner.clone()), &new_account);
        env.storage().persistent().extend_ttl(&DataKey::Account(owner.clone()), 5000, 5000);
        
        log!(&env, "Household registered successfully");
    }
    
    // Function 2: Add energy credits (for households with surplus energy)
    pub fn add_energy_credits(env: Env, owner: Address, credits: i64) {
        owner.require_auth();
        
        if credits <= 0 {
            log!(&env, "Credits must be positive");
            panic!("Credits must be positive");
        }
        
        let mut account = Self::get_account(env.clone(), owner.clone());
        account.credits += credits;
        
        env.storage().persistent().set(&DataKey::Account(owner.clone()), &account);
        env.storage().persistent().extend_ttl(&DataKey::Account(owner.clone()), 5000, 5000);
        
        log!(&env, "Added {} energy credits", credits);
    }
    
    // Function 3: Create a sell offer for energy credits
    pub fn create_sell_offer(env: Env, seller: Address, credits: i64, price_per_credit: i64) -> u64 {
        seller.require_auth();
        
        if credits <= 0 || price_per_credit <= 0 {
            log!(&env, "Invalid credits or price");
            panic!("Invalid credits or price");
        }
        
        let mut account = Self::get_account(env.clone(), seller.clone());
        
        // Check if seller has enough credits
        if account.credits < credits {
            log!(&env, "Insufficient energy credits");
            panic!("Insufficient energy credits");
        }
        
        // Deduct credits from seller's account (lock them in the offer)
        account.credits -= credits;
        env.storage().persistent().set(&DataKey::Account(seller.clone()), &account);
        
        // Create new offer
        let mut offer_count: u64 = env.storage().instance().get(&OFFER_COUNT).unwrap_or(0);
        offer_count += 1;
        
        let offer = TradeOffer {
            offer_id: offer_count,
            seller: seller.clone(),
            credits,
            price_per_credit,
            is_active: true,
        };
        
        env.storage().persistent().set(&DataKey::Offer(offer_count), &offer);
        env.storage().persistent().extend_ttl(&DataKey::Offer(offer_count), 5000, 5000);
        env.storage().instance().set(&OFFER_COUNT, &offer_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Sell offer created with ID: {}", offer_count);
        offer_count
    }
    
    // Function 4: Buy energy credits from an offer
    pub fn buy_energy_credits(env: Env, buyer: Address, offer_id: u64) {
        buyer.require_auth();
        
        let mut offer = Self::get_offer(env.clone(), offer_id);
        
        if !offer.is_active {
            log!(&env, "Offer is not active");
            panic!("Offer is not active");
        }
        
        if offer.seller == buyer {
            log!(&env, "Cannot buy your own offer");
            panic!("Cannot buy your own offer");
        }
        
        // Update buyer account
        let mut buyer_account = Self::get_account(env.clone(), buyer.clone());
        buyer_account.credits += offer.credits;
        buyer_account.total_bought += offer.credits;
        
        // Update seller account
        let mut seller_account = Self::get_account(env.clone(), offer.seller.clone());
        seller_account.total_sold += offer.credits;
        
        // Mark offer as inactive
        offer.is_active = false;
        
        // Save all changes
        env.storage().persistent().set(&DataKey::Account(buyer.clone()), &buyer_account);
        env.storage().persistent().set(&DataKey::Account(offer.seller.clone()), &seller_account);
        env.storage().persistent().set(&DataKey::Offer(offer_id), &offer);
        
        env.storage().persistent().extend_ttl(&DataKey::Account(buyer.clone()), 5000, 5000);
        env.storage().persistent().extend_ttl(&DataKey::Account(offer.seller.clone()), 5000, 5000);
        env.storage().persistent().extend_ttl(&DataKey::Offer(offer_id), 5000, 5000);
        
        log!(&env, "Energy credits purchased successfully");
    }
    
    // Helper function to get account (returns default if not found)
    pub fn get_account(env: Env, owner: Address) -> EnergyAccount {
        env.storage()
            .persistent()
            .get(&DataKey::Account(owner.clone()))
            .unwrap_or(EnergyAccount {
                owner,
                credits: 0,
                total_bought: 0,
                total_sold: 0,
            })
    }
    
    // Helper function to get offer
    pub fn get_offer(env: Env, offer_id: u64) -> TradeOffer {
        env.storage()
            .persistent()
            .get(&DataKey::Offer(offer_id))
            .unwrap_or_else(|| {
                log!(&env, "Offer not found");
                panic!("Offer not found")
            })
    }
}