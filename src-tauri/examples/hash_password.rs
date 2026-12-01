//! Hashea una contraseña con el mismo Argon2 que usa la app (`auth::hash_password`),
//! para poder resetear a mano `users.password_hash` en la base de un negocio
//! puntual (ej. Railway) sin pasar por la UI -- por ejemplo cuando el owner
//! perdió su contraseña y no hay otro usuario que pueda resetearsela desde
//! adentro de la app.
//!
//! Uso:
//!   cargo run --example hash_password -- "nueva contraseña"

use aura_studio_lib::auth::hash_password;

fn main() {
    let password = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("Uso: cargo run --example hash_password -- \"nueva contraseña\"");
            std::process::exit(1);
        }
    };

    match hash_password(&password) {
        Ok(hash) => println!("{hash}"),
        Err(e) => {
            eprintln!("Error al hashear: {e}");
            std::process::exit(1);
        }
    }
}
