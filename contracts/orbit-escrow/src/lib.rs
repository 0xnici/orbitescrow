#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, BytesN, Env,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotFound = 1,
    BadAmount = 2,
    BadDeadline = 3,
    WrongState = 4,
    DeadlinePassed = 5,
    DeadlineNotReached = 6,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Status {
    Funded,
    ProofSubmitted,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone)]
pub struct Escrow {
    pub client: Address,
    pub creator: Address,
    pub token: Address,
    pub amount: i128,
    pub deadline: u64,
    pub proof: Option<BytesN<32>>,
    pub status: Status,
}

#[contracttype]
pub enum DataKey {
    NextId,
    Escrow(u64),
}

#[contract]
pub struct OrbitEscrow;

#[contractimpl]
impl OrbitEscrow {
    /// Client locks `amount` of `token` (native XLM SAC on testnet) for `creator`.
    pub fn create_and_fund(
        env: Env,
        client: Address,
        creator: Address,
        token: Address,
        amount: i128,
        deadline: u64,
    ) -> Result<u64, Error> {
        client.require_auth();
        if amount <= 0 {
            return Err(Error::BadAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::BadDeadline);
        }
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&client, &env.current_contract_address(), &amount);

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        let escrow = Escrow {
            client,
            creator,
            token,
            amount,
            deadline,
            proof: None,
            status: Status::Funded,
        };
        env.storage().instance().set(&DataKey::Escrow(id), &escrow);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        env.storage().instance().extend_ttl(100_000, 100_000);
        Ok(id)
    }

    /// Creator commits a SHA-256 hash of the delivered work.
    pub fn submit_proof(env: Env, id: u64, proof: BytesN<32>) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.creator.require_auth();
        if escrow.status != Status::Funded {
            return Err(Error::WrongState);
        }
        if env.ledger().timestamp() > escrow.deadline {
            return Err(Error::DeadlinePassed);
        }
        escrow.proof = Some(proof);
        escrow.status = Status::ProofSubmitted;
        env.storage().instance().set(&DataKey::Escrow(id), &escrow);
        Ok(())
    }

    /// Client releases the locked funds to the creator after proof.
    pub fn release(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.client.require_auth();
        if escrow.status != Status::ProofSubmitted {
            return Err(Error::WrongState);
        }
        escrow.status = Status::Released;
        env.storage().instance().set(&DataKey::Escrow(id), &escrow);
        token::Client::new(&env, &escrow.token).transfer(
            &env.current_contract_address(),
            &escrow.creator,
            &escrow.amount,
        );
        Ok(())
    }

    /// Client takes the funds back before any proof is submitted.
    pub fn refund(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.client.require_auth();
        if escrow.status != Status::Funded {
            return Err(Error::WrongState);
        }
        Self::pay_back(&env, id, &mut escrow);
        Ok(())
    }

    /// Anyone can trigger the refund after the deadline with no proof,
    /// so funds never get stuck if the client disappears.
    pub fn claim_timeout_refund(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        if escrow.status != Status::Funded {
            return Err(Error::WrongState);
        }
        if env.ledger().timestamp() <= escrow.deadline {
            return Err(Error::DeadlineNotReached);
        }
        Self::pay_back(&env, id, &mut escrow);
        Ok(())
    }

    pub fn get_escrow(env: Env, id: u64) -> Result<Escrow, Error> {
        Self::load(&env, id)
    }

    pub fn escrow_count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::NextId).unwrap_or(0)
    }

    fn load(env: &Env, id: u64) -> Result<Escrow, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Escrow(id))
            .ok_or(Error::NotFound)
    }

    fn pay_back(env: &Env, id: u64, escrow: &mut Escrow) {
        escrow.status = Status::Refunded;
        env.storage().instance().set(&DataKey::Escrow(id), escrow);
        token::Client::new(env, &escrow.token).transfer(
            &env.current_contract_address(),
            &escrow.client,
            &escrow.amount,
        );
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger};
    use soroban_sdk::{token, Env};

    fn setup() -> (Env, OrbitEscrowClient<'static>, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|l| l.timestamp = 1_000);
        let contract_id = env.register(OrbitEscrow, ());
        let client = OrbitEscrowClient::new(&env, &contract_id);
        let payer = Address::generate(&env);
        let creator = Address::generate(&env);
        let sac = env.register_stellar_asset_contract_v2(payer.clone());
        token::StellarAssetClient::new(&env, &sac.address()).mint(&payer, &10_000);
        (env, client, payer, creator, sac.address())
    }

    #[test]
    fn full_release_flow() {
        let (env, client, payer, creator, token) = setup();
        let id = client.create_and_fund(&payer, &creator, &token, &2_500, &2_000);
        assert_eq!(client.get_escrow(&id).status, Status::Funded);
        let proof = BytesN::from_array(&env, &[7u8; 32]);
        client.submit_proof(&id, &proof);
        assert_eq!(client.get_escrow(&id).status, Status::ProofSubmitted);
        client.release(&id);
        assert_eq!(client.get_escrow(&id).status, Status::Released);
        assert_eq!(token::Client::new(&env, &token).balance(&creator), 2_500);
    }

    #[test]
    fn refund_and_timeout_paths() {
        let (env, client, payer, creator, token) = setup();
        let a = client.create_and_fund(&payer, &creator, &token, &1_000, &2_000);
        client.refund(&a);
        assert_eq!(client.get_escrow(&a).status, Status::Refunded);

        let b = client.create_and_fund(&payer, &creator, &token, &1_000, &2_000);
        assert!(client.try_claim_timeout_refund(&b).is_err());
        env.ledger().with_mut(|l| l.timestamp = 2_001);
        client.claim_timeout_refund(&b);
        assert_eq!(client.get_escrow(&b).status, Status::Refunded);
        assert_eq!(token::Client::new(&env, &token).balance(&payer), 10_000);
    }

    #[test]
    fn rejects_bad_input_and_wrong_state() {
        let (_env, client, payer, creator, token) = setup();
        assert!(client.try_create_and_fund(&payer, &creator, &token, &0, &2_000).is_err());
        assert!(client.try_create_and_fund(&payer, &creator, &token, &100, &500).is_err());
        let id = client.create_and_fund(&payer, &creator, &token, &100, &2_000);
        assert!(client.try_release(&id).is_err());
    }

    #[test]
    fn terminal_states_cannot_transition_again() {
        let (env, client, payer, creator, token) = setup();
        let proof = BytesN::from_array(&env, &[9u8; 32]);

        // Released is final: no second release, no refund after proof.
        let id = client.create_and_fund(&payer, &creator, &token, &100, &2_000);
        client.submit_proof(&id, &proof);
        assert!(client.try_refund(&id).is_err());
        client.release(&id);
        assert!(client.try_release(&id).is_err());
        assert!(client.try_submit_proof(&id, &proof).is_err());

        // Proof after the deadline is rejected, timeout refund still works.
        let late = client.create_and_fund(&payer, &creator, &token, &100, &2_000);
        env.ledger().with_mut(|l| l.timestamp = 2_001);
        assert!(client.try_submit_proof(&late, &proof).is_err());
        client.claim_timeout_refund(&late);
        assert!(client.try_claim_timeout_refund(&late).is_err());

        // Unknown escrow IDs are rejected everywhere.
        assert!(client.try_get_escrow(&999).is_err());
        assert!(client.try_release(&999).is_err());
    }

    #[test]
    fn rejects_negative_amount_and_deadline_not_in_future() {
        let (_env, client, payer, creator, token) = setup();
        // Negative i128 amounts must never reach token.transfer.
        assert!(client
            .try_create_and_fund(&payer, &creator, &token, &-100, &2_000)
            .is_err());
        // Deadline equal to the current ledger timestamp (1_000) is not future.
        assert!(client
            .try_create_and_fund(&payer, &creator, &token, &100, &1_000)
            .is_err());
        assert_eq!(client.escrow_count(), 0);
        assert_eq!(token::Client::new(&_env, &token).balance(&payer), 10_000);
    }

    #[test]
    fn deadline_boundary_proof_ok_timeout_not_yet() {
        let (env, client, payer, creator, token) = setup();
        let proof = BytesN::from_array(&env, &[3u8; 32]);
        let id = client.create_and_fund(&payer, &creator, &token, &100, &2_000);
        // Exactly at the deadline: proof is still accepted.
        env.ledger().with_mut(|l| l.timestamp = 2_000);
        client.submit_proof(&id, &proof);
        assert_eq!(client.get_escrow(&id).status, Status::ProofSubmitted);
        // Release after the deadline still works once proof is in.
        env.ledger().with_mut(|l| l.timestamp = 9_999);
        client.release(&id);
        assert_eq!(token::Client::new(&env, &token).balance(&creator), 100);

        // Exactly at the deadline: timeout refund is not yet available.
        let other = client.create_and_fund(&payer, &creator, &token, &100, &20_000);
        env.ledger().with_mut(|l| l.timestamp = 20_000);
        assert!(client.try_claim_timeout_refund(&other).is_err());
        env.ledger().with_mut(|l| l.timestamp = 20_001);
        client.claim_timeout_refund(&other);
        assert_eq!(client.get_escrow(&other).status, Status::Refunded);
    }

    #[test]
    fn separate_escrows_have_independent_ids_and_funds() {
        let (env, client, payer, creator, token) = setup();
        let proof = BytesN::from_array(&env, &[5u8; 32]);
        let a = client.create_and_fund(&payer, &creator, &token, &300, &2_000);
        let b = client.create_and_fund(&payer, &creator, &token, &700, &2_000);
        assert_ne!(a, b);
        assert_eq!(client.escrow_count(), 2);
        // Releasing one escrow must not touch the other escrow's funds.
        client.submit_proof(&a, &proof);
        client.release(&a);
        assert_eq!(client.get_escrow(&b).status, Status::Funded);
        assert_eq!(token::Client::new(&env, &token).balance(&creator), 300);
        client.refund(&b);
        assert_eq!(token::Client::new(&env, &token).balance(&payer), 9_700);
    }

    #[test]
    fn auth_is_required_from_the_right_party() {
        let (env, client, payer, creator, token) = setup();
        let proof = BytesN::from_array(&env, &[11u8; 32]);

        // create_and_fund authorizes the client who funds it.
        let id = client.create_and_fund(&payer, &creator, &token, &100, &2_000);
        assert!(env.auths().iter().any(|(addr, _)| addr == &payer));

        // submit_proof authorizes the creator stored in the escrow.
        client.submit_proof(&id, &proof);
        assert!(env.auths().iter().any(|(addr, _)| addr == &creator));

        // release authorizes the client stored in the escrow.
        client.release(&id);
        assert!(env.auths().iter().any(|(addr, _)| addr == &payer));

        // With no mocked auths at all, every privileged path must fail.
        let id2 = client.create_and_fund(&payer, &creator, &token, &100, &2_000);
        env.mock_auths(&[]);
        assert!(client.try_submit_proof(&id2, &proof).is_err());
        assert!(client.try_refund(&id2).is_err());
        assert!(client
            .try_create_and_fund(&payer, &creator, &token, &100, &2_000)
            .is_err());
    }
}
