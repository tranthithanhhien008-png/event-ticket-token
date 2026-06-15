# Event Ticket Token

## Problem

Traditional event tickets can be duplicated, resold fraudulently, or reused, making ticket verification difficult for organizers.

## Solution

We built a blockchain-based Event Ticket Token on Stellar Soroban that allows organizers to issue, transfer, verify, and revoke digital tickets securely.

## Why Stellar

Stellar provides low transaction fees, fast settlement, and Soroban smart contracts, making digital ticket management efficient and affordable.

## Target User

Event organizers, conference hosts, universities, concert managers, and attendees who need secure digital ticketing.

## Live Demo

* Network: Stellar Testnet

* Contract ID: `CAAUZX5VWKFAWMDEM3CN6FIGSPJYI36GGT77A2A6QMJAQIDLWMQ75BHL`

* Transaction: `YOUR_DEPLOY_TRANSACTION_URL`

## How to Run

1. Clone repository:
   git clone https://github.com/yourname/event-ticket-token.git

2. Open the project in Soroban Studio or a local Rust environment.

3. Build contract:
   stellar contract build

4. Deploy contract to Stellar Testnet.

5. Test the following functions:

   * mint()
   * get_ticket()
   * transfer()
   * use_ticket()
   * clawback()

## Tech Stack

* Smart Contract: Rust / Soroban SDK v25
* Wallet: Freighter
* Network: Stellar Testnet
* Development Environment: Soroban Studio

## Features

* Create NFT-style event tickets
* Transfer ticket ownership
* Check-in verification
* Fraud prevention through clawback
* On-chain ticket records

## Team

* [Your Name]
* [University]
* [Year]
* [Email]
