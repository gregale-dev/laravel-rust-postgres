# Laravel Rust + PostgreSQL on Gregale

This starter runs a Laravel Rust HTTP API in Docker and uses Gregale-managed
PostgreSQL. The release command runs the embedded Laravel migration; the
serving app uses a separate, narrower database role. It is a smoke-test fixture,
not a production API. Leave request authentication on and use synthetic data.

See [Deploy a Rust app on Gregale](https://gregale.dev/docs/deploy-rust) for deploying it and
[Run Postgres migrations without giving your app schema permissions](https://gregale.dev/docs/postgres-migration-role-vs-app-role)
for the two database roles. The starter is pinned to Laravel Rust 0.1.2 and
commits its Cargo.lock. It does not use a frontend, queues, or a scheduler.
