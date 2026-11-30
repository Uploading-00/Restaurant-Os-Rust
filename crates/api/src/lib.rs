//! HTTP layer for the Rust rewrite: Actix handlers, DTOs and guards.

pub mod app;
pub mod auth;
pub mod auth_guard;
pub mod catalog;
pub mod catalog_modifiers;
pub mod config;
pub mod error;
pub mod health;
pub mod kitchen;
pub mod menu;
pub mod orders;
pub mod orders_ops;
pub mod payment;
pub mod serde_utils;
pub mod setup;
pub mod uploads;
pub mod users;

pub use error::ApiError;
