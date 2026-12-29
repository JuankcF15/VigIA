mod error;
mod middleware;
mod response;
mod routes;
mod state;

pub use routes::router;
pub use state::AppState;

#[cfg(test)]
mod tests {
    use super::response::validate_limit;

    #[test]
    fn defaults_and_bounds_api_limit() {
        assert_eq!(validate_limit(None).expect("default should be valid"), 50);
        assert!(validate_limit(Some(0)).is_err());
        assert!(validate_limit(Some(1_001)).is_err());
    }
}
