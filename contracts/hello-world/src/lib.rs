#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, String,
};

#[contract]
pub struct EventTicketContract;

#[contracttype]
#[derive(Clone)]
pub struct Ticket {
    pub id: u64,
    pub owner: Address,
    pub event_name: String,
    pub seat: String,
    pub used: bool,
}

#[contracttype]
pub enum DataKey {
    Ticket(u64),
    Counter,
}

#[contractimpl]
impl EventTicketContract {

    // Mint ticket
    pub fn mint(
        env: Env,
        owner: Address,
        event_name: String,
        seat: String,
    ) -> u64 {

        let mut counter: u64 = env
            .storage()
            .instance()
            .get(&DataKey::Counter)
            .unwrap_or(0);

        counter += 1;

        let ticket = Ticket {
            id: counter,
            owner,
            event_name,
            seat,
            used: false,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(counter), &ticket);

        env.storage()
            .instance()
            .set(&DataKey::Counter, &counter);

        counter
    }

    // View ticket
    pub fn get_ticket(
        env: Env,
        ticket_id: u64,
    ) -> Ticket {

        env.storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap()
    }

    // Check-in ticket
    pub fn use_ticket(
        env: Env,
        ticket_id: u64,
    ) {

        let mut ticket: Ticket = env
            .storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap();

        if ticket.used {
            panic!("Ticket already used");
        }

        ticket.used = true;

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(ticket_id), &ticket);
    }

    // Transfer ticket
    pub fn transfer(
        env: Env,
        ticket_id: u64,
        new_owner: Address,
    ) {

        let mut ticket: Ticket = env
            .storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap();

        ticket.owner = new_owner;

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(ticket_id), &ticket);
    }

    // Clawback ticket
    pub fn clawback(
        env: Env,
        ticket_id: u64,
    ) {

        env.storage()
            .persistent()
            .remove(&DataKey::Ticket(ticket_id));
    }
}