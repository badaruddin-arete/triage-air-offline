use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use triage_cli::{jalankan, pesan_galat_argumen, urai_argumen};

fn main() -> ExitCode {
    let cli = match urai_argumen(std::env::args_os()) {
        Ok(cli) => cli,
        Err(e) => match pesan_galat_argumen(&e) {
            Some(pesan) => {
                eprintln!("galat: {pesan}");
                return ExitCode::from(2);
            }
            None => e.exit(),
        },
    };
    let sekarang_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    match jalankan(&cli, sekarang_ms) {
        Ok(keluaran) => {
            println!("{keluaran}");
            ExitCode::SUCCESS
        }
        Err(galat) => {
            eprintln!("galat: {galat}");
            ExitCode::FAILURE
        }
    }
}
