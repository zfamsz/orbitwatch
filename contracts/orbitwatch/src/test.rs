#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, String};

fn setup() -> (Env, OrbitWatchClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(OrbitWatch, ());
    let client = OrbitWatchClient::new(&env, &contract_id);
    (env, client)
}

#[test]
fn add_report_and_read_back() {
    let (env, client) = setup();
    let reporter = Address::generate(&env);
    let target = String::from_str(&env, "GSCAMEXAMPLE");

    let id = client.add_report(
        &reporter,
        &target,
        &String::from_str(&env, "phishing"),
        &String::from_str(&env, "sha256:abc"),
    );
    assert_eq!(id, 0);
    assert_eq!(client.report_count(), 1);

    let report = client.get_report(&id);
    assert_eq!(report.reporter, reporter);
    assert_eq!(report.target, target);
    assert_eq!(report.up_votes, 0);

    let ids = client.list_by_target(&target);
    assert_eq!(ids.len(), 1);
    assert_eq!(ids.get(0), Some(0));
    assert_eq!(client.risk_score(&target), 10);
}

#[test]
fn double_vote_is_rejected() {
    let (env, client) = setup();
    let reporter = Address::generate(&env);
    let voter = Address::generate(&env);
    let target = String::from_str(&env, "GSCAMEXAMPLE");

    let id = client.add_report(
        &reporter,
        &target,
        &String::from_str(&env, "phishing"),
        &String::from_str(&env, "sha256:abc"),
    );
    client.vote(&id, &voter, &true);
    let second = client.try_vote(&id, &voter, &true);
    assert_eq!(second, Err(Ok(Error::AlreadyVoted)));
}

#[test]
fn reporter_cannot_vote_own_report() {
    let (env, client) = setup();
    let reporter = Address::generate(&env);
    let target = String::from_str(&env, "GSCAMEXAMPLE");

    let id = client.add_report(
        &reporter,
        &target,
        &String::from_str(&env, "phishing"),
        &String::from_str(&env, "sha256:abc"),
    );
    let result = client.try_vote(&id, &reporter, &true);
    assert_eq!(result, Err(Ok(Error::SelfVote)));
}

#[test]
fn supporting_vote_raises_risk_score() {
    let (env, client) = setup();
    let reporter = Address::generate(&env);
    let voter = Address::generate(&env);
    let target = String::from_str(&env, "GSCAMEXAMPLE");

    let id = client.add_report(
        &reporter,
        &target,
        &String::from_str(&env, "phishing"),
        &String::from_str(&env, "sha256:abc"),
    );
    assert_eq!(client.risk_score(&target), 10);
    client.vote(&id, &voter, &true);
    assert_eq!(client.risk_score(&target), 15);
    assert_eq!(client.get_report(&id).up_votes, 1);
}

#[test]
fn unknown_report_errors() {
    let (_env, client) = setup();
    let result = client.try_get_report(&99);
    assert_eq!(result, Err(Ok(Error::ReportNotFound)));
}
