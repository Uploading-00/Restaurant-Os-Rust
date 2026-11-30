# Restaurant OS - Rust

نسخة Rust موازية لنظام Restaurant OS، مبنية على Actix Web وDiesel وPostgreSQL، مع واجهة React موازية في `web/`.

## الحالة

- الخادم الأساسي وواجهات الهوية والكتالوج والطلبات والمطبخ والدفع منفذة وتغطيها اختبارات تكامل حقيقية.
- واجهات KDS واللوحة والإعدادات والتقارير والوردية والصالة لم تُكتمل بعد؛ راجع `docs/WEB_TODO.md`.
- النسخة TypeScript الأصلية في `apps/` و`packages/` لا تعدّل في العمل على النسخة الموازية.

## المتطلبات

- Rust toolchain محدد في `rust-toolchain.toml`
- PostgreSQL عبر Docker Compose أو PostgreSQL محلي على المنفذ `5433`
- Node.js وnpm للواجهة

## التشغيل المحلي

```bash
docker compose up -d postgres
cp .env.example .env

export DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros
export SESSION_KEY="$(openssl rand -hex 64)"
cargo run -p ros-server

npm --prefix web install
npm --prefix web run dev
```

الواجهة تعمل افتراضياً على `http://127.0.0.1:5174` والخادم على `http://127.0.0.1:3001`.

## الاختبارات والجودة

```bash
export DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
npm --prefix web test
npm --prefix web run typecheck
npm --prefix web run build
```

## المسارات الرئيسية

- `/setup` و`/login`
- `/admin` و`/catalog`
- `/pos`
- `/waiter`
- `/api/v1/*`

راجع [المواصفة](docs/SPEC.md)، [مواصفة الويب](docs/WEB_SPEC.md)، و[سجل التحقق](docs/VERIFICATION.md).

## المساهمة والإصدارات

- [CONTRIBUTING.md](CONTRIBUTING.md)
- [SECURITY.md](SECURITY.md)
- لا تضع الأسرار أو كلمات مرور الإنتاج في المستودع.
