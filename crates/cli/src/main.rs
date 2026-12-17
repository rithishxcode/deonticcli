//! `attest` — reconcile a wallet set against a ledger export and emit a
//! cryptographically verifiable attestation report.

use anyhow::{bail, Context, Result};
use attestation_chain_reader::{read_live, read_snapshot, ChainRead, WalletSet, USDC_BASE_MAINNET};
use attestation_core::{
    canonicalize, match_entries, merkle_proof, merkle_root, verify_proof, MatchMode, MerkleProof,
};
use attestation_ledger_adapter::load_ledger;
use attestation_report::{
    match_result_root, render_markdown, sign_report, verify_signature, AttestationBody, Report,
};
use alloy_primitives::Address;
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "attest",
    version,
    about = "Signed, independently re-verifiable reconciliation between on-chain USDC state and an internal ledger"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    /// One wallet per customer, compared 1:1 by entity id.
    Entity,
    /// Omnibus custody wallet(s) vs. the sum of ledger liabilities.
    Aggregate,
}

impl From<Mode> for MatchMode {
    fn from(m: Mode) -> Self {
        match m {
            Mode::Entity => MatchMode::Entity,
            Mode::Aggregate => MatchMode::Aggregate,
        }
    }
}

#[derive(clap::Args)]
struct ChainSource {
    /// RPC endpoint for live reads (e.g. https://mainnet.base.org)
    #[arg(long, conflicts_with = "snapshot")]
    rpc_url: Option<String>,
    /// Offline chain snapshot JSON (block_number, block_timestamp, balances)
    #[arg(long)]
    snapshot: Option<PathBuf>,
    /// Block height to read at (defaults to latest for live reads)
    #[arg(long)]
    block: Option<u64>,
    /// USDC token contract address
    #[arg(long, default_value = USDC_BASE_MAINNET)]
    usdc: String,
}

impl ChainSource {
    async fn read(&self, wallets: &WalletSet, use_entities: bool) -> Result<ChainRead> {
        match (&self.snapshot, &self.rpc_url) {
            (Some(path), _) => {
                read_snapshot(path, wallets, use_entities).context("reading chain snapshot")
            }
            (None, Some(rpc)) => read_live(rpc, &self.usdc, wallets, self.block, use_entities)
                .await
                .context("reading chain state over RPC"),
            (None, None) => bail!("provide either --rpc-url or --snapshot"),
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Reconcile, commit, sign — produces report.json and report.md
    Attest {
        /// Ledger export (.csv or .json) with entity_id, asset, amount, timestamp
        #[arg(long)]
        ledger: PathBuf,
        /// Wallet set JSON: {"wallets": {"0x..": "entity_id", ...}}
        #[arg(long)]
        wallets: PathBuf,
        #[arg(long, value_enum, default_value = "aggregate")]
        mode: Mode,
        #[command(flatten)]
        chain: ChainSource,
        /// EIP-712 domain chain id (8453 = Base mainnet, 84532 = Base Sepolia)
        #[arg(long, default_value = "8453")]
        chain_id: u64,
        /// Signing key, hex. Prefer the env var over the flag.
        #[arg(long, env = "ATTEST_PRIVATE_KEY", hide_env_values = true)]
        private_key: String,
        /// Output directory for report.json and report.md
        #[arg(long, default_value = ".")]
        out: PathBuf,
    },
    /// Re-verify a published report: signature, and roots if sources are given
    #[command(after_help = "\
Exit codes:
  0  report is authentic and records matched: true
     (or is authentic and --allow-discrepancy was passed)
  1  verification failure: invalid signature, root mismatch, or error
  2  report is authentic but records a discrepancy (matched: false)")]
    Verify {
        /// The report.json to verify
        #[arg(long)]
        report: PathBuf,
        /// Trusted signer address expected to have signed the report
        #[arg(long)]
        expected_signer: String,
        /// Re-derive the ledger root from this export and compare
        #[arg(long)]
        ledger: Option<PathBuf>,
        /// Wallet set (required to re-derive the chain root)
        #[arg(long)]
        wallets: Option<PathBuf>,
        #[command(flatten)]
        chain: ChainSource,
        /// Exit 0 on authenticity alone, even if the report records a
        /// discrepancy (matched: false)
        #[arg(long)]
        allow_discrepancy: bool,
    },
    /// Merkle inclusion proof for one ledger entry (prove a single balance
    /// without exposing the rest of the ledger)
    Proof {
        #[arg(long)]
        ledger: PathBuf,
        /// Entity to prove inclusion for
        #[arg(long, required_unless_present = "verify", conflicts_with = "verify")]
        entity: Option<String>,
        /// Instead of generating: verify a proof JSON produced earlier
        #[arg(long)]
        verify: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Attest {
            ledger,
            wallets,
            mode,
            chain,
            chain_id,
            private_key,
            out,
        } => attest(ledger, wallets, mode, chain, chain_id, &private_key, out).await,
        Command::Verify {
            report,
            expected_signer,
            ledger,
            wallets,
            chain,
            allow_discrepancy,
        } => verify(report, expected_signer, ledger, wallets, chain, allow_discrepancy).await,
        Command::Proof {
            ledger,
            entity,
            verify,
        } => proof(ledger, entity, verify),
    }
}

async fn attest(
    ledger_path: PathBuf,
    wallets_path: PathBuf,
    mode: Mode,
    chain: ChainSource,
    chain_id: u64,
    private_key: &str,
    out: PathBuf,
) -> Result<()> {
    let mode: MatchMode = mode.into();
    let use_entities = mode == MatchMode::Entity;

    let ledger = load_ledger(&ledger_path).context("loading ledger export")?;
    let wallets = WalletSet::load(&wallets_path).context("loading wallet set")?;
    let chain_read = chain.read(&wallets, use_entities).await?;

    let result = match_entries(&ledger, &chain_read.entries, mode).context("matching entries")?;
    let body = AttestationBody {
        ledger_root: merkle_root(&ledger),
        chain_root: merkle_root(&chain_read.entries),
        match_result_root: match_result_root(&result).context("hashing match result")?,
        block_number: chain_read.block_number,
        block_timestamp: chain_read.block_timestamp,
        matched: result.matched,
        discrepancy_count: result.discrepancies.len() as u64,
    };

    let report = sign_report(body, result, chain_id, private_key)?;

    std::fs::create_dir_all(&out)?;
    let json_path = out.join("report.json");
    let md_path = out.join("report.md");
    std::fs::write(&json_path, serde_json::to_string_pretty(&report)?)?;
    std::fs::write(&md_path, render_markdown(&report))?;

    let a = &report.attestation;
    println!(
        "{} at block {} — ledger root {}, chain root {}",
        if a.matched { "MATCHED" } else { "DISCREPANCY" },
        a.block_number,
        a.ledger_root,
        a.chain_root
    );
    println!("wrote {} and {}", json_path.display(), md_path.display());
    if !a.matched {
        std::process::exit(1);
    }
    Ok(())
}

async fn verify(
    report_path: PathBuf,
    expected_signer: String,
    ledger: Option<PathBuf>,
    wallets: Option<PathBuf>,
    chain: ChainSource,
    allow_discrepancy: bool,
) -> Result<()> {
    let report: Report = serde_json::from_str(
        &std::fs::read_to_string(&report_path).context("reading report")?,
    )
    .context("parsing report json")?;

    let expected_signer: Address = expected_signer
        .parse()
        .with_context(|| format!("invalid expected signer address {expected_signer:?}"))?;
    let v = verify_signature(&report, expected_signer)?;
    let mut ok = v.signature_valid;
    println!(
        "signature: {} (recovered {}, expected {})",
        if v.signature_valid { "VALID" } else { "INVALID" },
        v.recovered_signer
            .map(|a| a.to_string())
            .unwrap_or_else(|| "nothing".into()),
        expected_signer
    );
    println!(
        "match result: {}",
        if v.match_result_matches {
            "MATCHES SIGNED ROOT"
        } else {
            "MISMATCH"
        }
    );

    if let Some(ledger_path) = ledger {
        let entries = load_ledger(&ledger_path).context("loading ledger export")?;
        let derived = merkle_root(&entries);
        let matches = derived == report.attestation.ledger_root;
        ok &= matches;
        println!(
            "ledger root: {} (derived {derived})",
            if matches { "MATCHES" } else { "MISMATCH" }
        );
    }

    let has_chain_source = chain.snapshot.is_some() || chain.rpc_url.is_some();
    if let (Some(wallets_path), true) = (&wallets, has_chain_source) {
        let wallets = WalletSet::load(wallets_path).context("loading wallet set")?;
        let use_entities = report.match_result.mode == MatchMode::Entity;
        // Pin the re-read to the attested block so live verification is
        // byte-identical to the original read.
        let chain = ChainSource {
            block: Some(report.attestation.block_number),
            ..chain
        };
        let chain_read = chain.read(&wallets, use_entities).await?;
        let derived = merkle_root(&chain_read.entries);
        let matches = derived == report.attestation.chain_root;
        ok &= matches;
        println!(
            "chain root: {} (derived {derived})",
            if matches { "MATCHES" } else { "MISMATCH" }
        );
    } else if wallets.is_some() || has_chain_source {
        bail!("re-deriving the chain root needs both --wallets and a chain source (--snapshot or --rpc-url)");
    }

    println!("{}", if ok { "VERIFIED" } else { "VERIFICATION FAILED" });
    if !ok {
        std::process::exit(1);
    }
    // An authentic report attesting a discrepancy is not an all-clear: exit 2
    // so shell gates fail closed, distinct from exit 1 (not authentic).
    if !report.attestation.matched && !allow_discrepancy {
        println!(
            "report is authentic but records a DISCREPANCY (matched: false); \
             pass --allow-discrepancy to exit 0 on authenticity alone"
        );
        std::process::exit(2);
    }
    Ok(())
}

fn proof(ledger_path: PathBuf, entity: Option<String>, verify_path: Option<PathBuf>) -> Result<()> {
    if let Some(path) = verify_path {
        let proof: MerkleProof =
            serde_json::from_str(&std::fs::read_to_string(&path).context("reading proof")?)?;
        if verify_proof(&proof) {
            println!("proof VALID for root {}", proof.root);
            return Ok(());
        }
        println!("proof INVALID");
        std::process::exit(1);
    }

    let entity = entity.expect("clap enforces --entity unless --verify");
    let entries = canonicalize(load_ledger(&ledger_path).context("loading ledger export")?);
    let index = entries
        .iter()
        .position(|e| e.entity_id == entity)
        .with_context(|| format!("entity {entity:?} not found in ledger"))?;
    let proof = merkle_proof(&entries, index).expect("index in range");
    println!("{}", serde_json::to_string_pretty(&proof)?);
    Ok(())
}
