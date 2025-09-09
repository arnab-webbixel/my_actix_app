use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_exp_secs: u64,
    pub cookie_name: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok();

        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let jwt_exp_secs = env::var("JWT_EXP_SECS")
            .expect("JWT_EXP_SECS must be set")
            .parse()
            .expect("JWT_EXP_SECS must be a number");
        let cookie_name = env::var("COOKIE_NAME").expect("COOKIE_NAME must be set");

        Config {
            database_url,
            jwt_secret,
            jwt_exp_secs,
            cookie_name,
        }
    }
}
