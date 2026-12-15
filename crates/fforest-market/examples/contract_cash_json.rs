//! The same supplied Sim events as contract_cash_probe, including their
//! original source records, receipt dates and invoice allocations.
#[allow(dead_code)]
#[path = "contract_cash_probe.rs"]
mod fixture;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let report = fixture::sample_report()?;
    println!("{}", std::str::from_utf8(report.p8_bytes())?);
    Ok(())
}
