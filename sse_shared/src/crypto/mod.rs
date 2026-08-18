
use argon2::{
    Algorithm, 
    Argon2, 
    Params, 
    ParamsBuilder, 
    PasswordHasher, 
    Version, 
    password_hash::{
        SaltString, rand_core::OsRng,
    },
};

enum cfg {
    MCost(u32),
    TCost(u32),
    PCost(u32),
    OutputLen(usize)
}

trait Parameter {
    fn apply(
        self,
        builder : &mut ParamsBuilder
    ) -> Result<(), argon2::Error>;
}

impl Parameter for cfg {
    fn apply(
        self,
        builder : &mut ParamsBuilder
    ) -> Result<(), argon2::Error>
    {
        match self {
            cfg::MCost(v) => {builder.m_cost(v);}
            cfg::TCost(v) => {builder.t_cost(v);}
            cfg::PCost(v) => {builder.p_cost(v);}
            cfg::OutputLen(v) => {builder.output_len(v);}
        };
        Ok(())
    }
}

fn build_params(
    configs: Vec<cfg>
) -> Result<Params, argon2::Error>{
    let mut builder = ParamsBuilder::new();
    for c in configs {
        c.apply(&mut builder)?;
    }
    builder.build()
}

fn salter() -> SaltString{
    SaltString::generate(&mut OsRng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hashing() {
        let configs = vec![
            cfg::MCost(2056),
            cfg::TCost(3),
            cfg::PCost(2),
            cfg::OutputLen(33),
        ];

        let params = build_params(configs).unwrap();
        let salt = salter();
        let ag2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let pwd_hash = ag2.hash_password(b"kaye", &salt).unwrap();

        println!("hashed : {:?}\noriginal_pass: \"kaye\"", pwd_hash);
    }
}