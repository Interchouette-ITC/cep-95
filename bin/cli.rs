//! Odra CLI for deploying and exercising the tip `OwnedCep95` contract.

use cep_95::token::{OwnedCep95, OwnedCep95InitArgs};
use odra::casper_types::U256;
use odra::host::HostEnv;
use odra::prelude::Address;
use odra::schema::casper_contract_schema::NamedCLType;
use odra_cli::{
    deploy::DeployScript,
    scenario::{Args, Error, Scenario, ScenarioMetadata},
    CommandArg, ContractProvider, DeployedContractsContainer, DeployerExt, OdraCli,
};

/// Deploys `OwnedCep95` and registers it in the container.
pub struct OwnedCep95DeployScript;

impl DeployScript for OwnedCep95DeployScript {
    fn deploy(
        &self,
        env: &HostEnv,
        container: &mut DeployedContractsContainer,
    ) -> Result<(), odra_cli::deploy::Error> {
        let _contract = OwnedCep95::load_or_deploy(
            env,
            OwnedCep95InitArgs {
                name: "MYToken".to_string(),
                symbol: "MT".to_string(),
            },
            container,
            450_000_000_000,
        )?;

        Ok(())
    }
}

/// Mints then burns a token for a given recipient.
pub struct MintAndBurn;

impl Scenario for MintAndBurn {
    fn args(&self) -> Vec<CommandArg> {
        vec![
            CommandArg::new("to", "Token recipient", NamedCLType::Key).required(),
            CommandArg::new("token_id", "Token id", NamedCLType::U256).required(),
        ]
    }

    fn run(
        &self,
        env: &HostEnv,
        container: &DeployedContractsContainer,
        args: Args,
    ) -> Result<(), Error> {
        let mut contract = container.contract_ref::<OwnedCep95>(env)?;
        let to = args.get_single::<Address>("to")?;
        let token_id = args.get_single::<U256>("token_id")?;

        env.set_gas(50_000_000);
        contract.mint(to, token_id, vec![]);
        contract.burn(token_id);

        assert_eq!(
            contract.balance_of(to),
            U256::zero(),
            "Balance of recipient should be zero after minting and burning"
        );

        Ok(())
    }
}

impl ScenarioMetadata for MintAndBurn {
    const NAME: &'static str = "mint_and_burn";
    const DESCRIPTION: &'static str =
        "This scenario mints a token to a specified address and then burns it.";
}

/// Entrypoint for the Odra CLI binary.
pub fn main() {
    OdraCli::new()
        .about("CLI tool for cep_95 OwnedCep95 tip")
        .deploy(OwnedCep95DeployScript)
        .contract::<OwnedCep95>()
        .scenario(MintAndBurn)
        .build()
        .run();
}
