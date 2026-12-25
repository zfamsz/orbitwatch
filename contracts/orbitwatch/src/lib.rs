#![no_std]
//! OrbitWatch — on-chain registry of scam reports for Stellar addresses/assets.
//!
//! The contract only stores data. It never holds or moves funds.
//! Anyone can file a report about a target (an address or asset identifier
//! as a string), and anyone except the reporter can vote once per report.
//! A simple risk score per target is derived from report and vote counts.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, String, Vec,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    ReportNotFound = 1,
    AlreadyVoted = 2,
    SelfVote = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub id: u64,
    pub reporter: Address,
    pub target: String,
    pub category: String,
    pub evidence_hash: String,
    pub up_votes: u32,
    pub down_votes: u32,
    pub created_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetStats {
    pub reports: u32,
    pub up_votes: u32,
    pub down_votes: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    NextId,
    Report(u64),
    TargetReports(String),
    TargetStats(String),
    Voted(u64, Address),
}

const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND: u32 = 500_000;

#[contract]
pub struct OrbitWatch;

#[contractimpl]
impl OrbitWatch {
    /// File a scam report about `target`. Returns the new report id.
    pub fn add_report(
        env: Env,
        reporter: Address,
        target: String,
        category: String,
        evidence_hash: String,
    ) -> u64 {
        reporter.require_auth();

        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(0);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));

        let report = Report {
            id,
            reporter,
            target: target.clone(),
            category,
            evidence_hash,
            up_votes: 0,
            down_votes: 0,
            created_at: env.ledger().timestamp(),
        };
        let report_key = DataKey::Report(id);
        env.storage().persistent().set(&report_key, &report);
        env.storage()
            .persistent()
            .extend_ttl(&report_key, TTL_THRESHOLD, TTL_EXTEND);

        let list_key = DataKey::TargetReports(target.clone());
        let mut ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&list_key)
            .unwrap_or_else(|| Vec::new(&env));
        ids.push_back(id);
        env.storage().persistent().set(&list_key, &ids);
        env.storage()
            .persistent()
            .extend_ttl(&list_key, TTL_THRESHOLD, TTL_EXTEND);

        let stats_key = DataKey::TargetStats(target);
        let mut stats: TargetStats = env
            .storage()
            .persistent()
            .get(&stats_key)
            .unwrap_or(TargetStats {
                reports: 0,
                up_votes: 0,
                down_votes: 0,
            });
        stats.reports += 1;
        env.storage().persistent().set(&stats_key, &stats);
        env.storage()
            .persistent()
            .extend_ttl(&stats_key, TTL_THRESHOLD, TTL_EXTEND);

        id
    }

    /// Vote on a report. One vote per address per report; the reporter
    /// cannot vote on their own report.
    pub fn vote(env: Env, report_id: u64, voter: Address, support: bool) -> Result<(), Error> {
        voter.require_auth();

        let report_key = DataKey::Report(report_id);
        let mut report: Report = env
            .storage()
            .persistent()
            .get(&report_key)
            .ok_or(Error::ReportNotFound)?;

        if report.reporter == voter {
            return Err(Error::SelfVote);
        }

        let voted_key = DataKey::Voted(report_id, voter);
        if env.storage().persistent().has(&voted_key) {
            return Err(Error::AlreadyVoted);
        }
        env.storage().persistent().set(&voted_key, &true);
        env.storage()
            .persistent()
            .extend_ttl(&voted_key, TTL_THRESHOLD, TTL_EXTEND);

        if support {
            report.up_votes += 1;
        } else {
            report.down_votes += 1;
        }
        env.storage().persistent().set(&report_key, &report);

        let stats_key = DataKey::TargetStats(report.target.clone());
        let mut stats: TargetStats = env
            .storage()
            .persistent()
            .get(&stats_key)
            .unwrap_or(TargetStats {
                reports: 0,
                up_votes: 0,
                down_votes: 0,
            });
        if support {
            stats.up_votes += 1;
        } else {
            stats.down_votes += 1;
        }
        env.storage().persistent().set(&stats_key, &stats);

        Ok(())
    }

    pub fn get_report(env: Env, report_id: u64) -> Result<Report, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Report(report_id))
            .ok_or(Error::ReportNotFound)
    }

    /// All report ids filed against a target, oldest first.
    pub fn list_by_target(env: Env, target: String) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&DataKey::TargetReports(target))
            .unwrap_or_else(|| Vec::new(&env))
    }

    pub fn target_stats(env: Env, target: String) -> TargetStats {
        env.storage()
            .persistent()
            .get(&DataKey::TargetStats(target))
            .unwrap_or(TargetStats {
                reports: 0,
                up_votes: 0,
                down_votes: 0,
            })
    }

    /// Risk score for a target: 10 per report, +5 per supporting vote,
    /// -5 per opposing vote, never below zero.
    pub fn risk_score(env: Env, target: String) -> i64 {
        let stats = Self::target_stats(env, target);
        let score = stats.reports as i64 * 10 + stats.up_votes as i64 * 5
            - stats.down_votes as i64 * 5;
        if score < 0 {
            0
        } else {
            score
        }
    }

    pub fn report_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(0)
    }
}

mod test;
