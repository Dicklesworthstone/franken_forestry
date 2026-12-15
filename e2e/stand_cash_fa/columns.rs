//! Compiled only in the private fa-reference export by stand_cash_fa.py.
//! Input is sorted synthetic control detail, never journal instructions.
use fa_reference::external_subledger::{Detail, summarize};
use std::io;

fn main() {
    let mut rows = Vec::new();
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let mut parts = line.split_ascii_whitespace();
        let mut source = [0; 32];
        let digest = parts.next().unwrap();
        assert_eq!(digest.len(), 64);
        for (index, byte) in source.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&digest[2 * index..2 * index + 2], 16).unwrap();
        }
        rows.push(Detail {
            source,
            account: parts.next().unwrap().parse().unwrap(),
            unit: parts.next().unwrap().parse().unwrap(),
            credit: match parts.next().unwrap() {
                "D" => false,
                "C" => true,
                _ => panic!("unknown control side"),
            },
            amount: parts.next().unwrap().parse().unwrap(),
            dimensions: vec![],
        });
        assert!(parts.next().is_none());
    }
    match summarize(&rows) {
        Ok(columns) => {
            for c in columns {
                println!(
                    "{} {} {} {}",
                    c.account,
                    c.unit,
                    if c.credit { "C" } else { "D" },
                    c.amount
                );
            }
        }
        Err(reason) => {
            eprintln!("{reason}");
            std::process::exit(2);
        }
    }
}
