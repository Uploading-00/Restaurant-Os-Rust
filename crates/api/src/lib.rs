//! HTTP layer for the Rust rewrite: Actix handlers, DTOs and guards.

pub mod app;
pub mod auth;
pub mod auth_guard;
pub mod catalog;
pub mod config;
pub mod error;
pub mod health;
pub mod kitchen;
pub mod orders;
pub mod payment;
pub mod setup;
pub mod users;

pub use error::ApiError;
