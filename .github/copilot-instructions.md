# API Gateway Copilot Instructions 🚀

**Quick Guide for Productivity:** Follow these rules to add features fast. Routes in `src/routes/`, controllers in `src/controllers/`, config in `src/config.rs`, errors handled properly.

## 1. Routes & Controllers 🔧

- **Routes:** Add handlers in `src/routes/{area}.rs` (e.g., `user.rs`). Only wire routes here.
- **Controllers:** Business logic in `src/controllers/{area}.rs`. Expose functions for routes to call.
- **Mod Files:** Update `src/routes/mod.rs` and `src/controllers/mod.rs` to export modules.
- **Main App:** Merge routers in `src/routes/mod.rs` using `router()`.

**Example (routes/mod.rs):**

```rust
pub mod health;
pub mod user;

use axum::Router;

pub fn router() -> Router {
    Router::new().merge(health::router()).merge(user::router())
}
```

## 2. Config & Env Vars 🌿

- **All env access:** Via `src/config.rs`. Document env vars, defaults, and usage.
- **Add new vars:** Parse, validate, and comment in `config.rs`.

## 3. Error Handling ⚠️

- **Use typed errors:** `Result<T, AppError>` with `thiserror::Error`.
- **Map to HTTP:** Implement `ResponseError` for status codes and JSON responses.
- **Safety:** Client-safe messages; log internals.

**Quick Error Enum:**

```rust
#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("not found")] NotFound,
    #[error("internal error")] Internal(#[from] anyhow::Error),
}
impl axum::response::IntoResponse for AppError { /* status codes */ }
```

## 4. Tests ✅

- Unit tests for controllers; integration for routes.
- Cover errors: invalid input, failures, missing env.

## Checklist 📋

- [ ] Routes in `src/routes/` + mod.rs
- [ ] Controllers in `src/controllers/` + mod.rs
- [ ] Env vars in `src/config.rs`
- [ ] Error handling with `AppError`
- [ ] Tests added

**Pro Tip:** Scaffold with existing patterns. Run tests after changes.
