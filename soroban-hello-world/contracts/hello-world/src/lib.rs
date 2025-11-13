#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, String, symbol_short};

// Structure to track creator's content and earnings
#[contracttype]
#[derive(Clone)]
pub struct Creator {
    pub address: Address,
    pub total_earnings: i128,
    pub content_count: u64,
}

// Structure to track content access payments
#[contracttype]
#[derive(Clone)]
pub struct ContentAccess {
    pub content_id: u64,
    pub creator: Address,
    pub price: i128,
    pub access_count: u64,
}

// Mapping for content access records
#[contracttype]
pub enum ContentBook {
    Content(u64)
}

// Mapping for creator records
#[contracttype]
pub enum CreatorBook {
    Creator(Address)
}

// Counter for unique content IDs
const CONTENT_COUNTER: Symbol = symbol_short!("CNT_CTR");

#[contract]
pub struct MicroPaymentContract;

#[contractimpl]
impl MicroPaymentContract {

    // Register a creator and their content with a price
    pub fn register_content(env: Env, creator: Address, price: i128) -> u64 {
        creator.require_auth();
        
        let mut content_count: u64 = env.storage().instance().get(&CONTENT_COUNTER).unwrap_or(0);
        content_count += 1;

        // Create content access record
        let content = ContentAccess {
            content_id: content_count,
            creator: creator.clone(),
            price,
            access_count: 0,
        };

        // Store content
        env.storage().instance().set(&ContentBook::Content(content_count), &content);
        
        // Update creator record
        let mut creator_data = Self::view_creator(env.clone(), creator.clone());
        creator_data.address = creator.clone();
        creator_data.content_count += 1;
        
        env.storage().instance().set(&CreatorBook::Creator(creator), &creator_data);
        env.storage().instance().set(&CONTENT_COUNTER, &content_count);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Content registered with ID: {}", content_count);
        content_count
    }

    // Fan pays to access content
    pub fn pay_for_access(env: Env, fan: Address, content_id: u64, amount: i128) {
        fan.require_auth();

        let mut content = Self::view_content(env.clone(), content_id);
        
        // Verify payment amount matches content price
        if amount < content.price {
            log!(&env, "Insufficient payment amount");
            panic!("Payment amount is less than content price");
        }

        // Update content access count
        content.access_count += 1;
        env.storage().instance().set(&ContentBook::Content(content_id), &content);

        // Update creator earnings
        let mut creator_data = Self::view_creator(env.clone(), content.creator.clone());
        creator_data.total_earnings += amount;
        env.storage().instance().set(&CreatorBook::Creator(content.creator.clone()), &creator_data);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Fan {} paid {} tokens for content {}", fan, amount, content_id);
    }

    // View content details by content ID
    pub fn view_content(env: Env, content_id: u64) -> ContentAccess {
        env.storage().instance().get(&ContentBook::Content(content_id)).unwrap_or(ContentAccess {
            content_id: 0,
            creator: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            price: 0,
            access_count: 0,
        })
    }

    // View creator stats
    pub fn view_creator(env: Env, creator: Address) -> Creator {
        env.storage().instance().get(&CreatorBook::Creator(creator.clone())).unwrap_or(Creator {
            address: creator,
            total_earnings: 0,
            content_count: 0,
        })
    }
}