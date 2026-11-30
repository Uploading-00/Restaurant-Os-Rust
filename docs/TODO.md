# قائمة مهام نسخة Rust الموازية — M1

**المواصفة:** `rust/docs/SPEC.md` — **الخطة:** `rust/docs/PLAN.md`
الترتيب مبني على التبعية؛ أول مهمة غير منجزة هي التالية.

---

## P0 — الأساس

### 1. هيكل Cargo والأدوات · S — منجز

- [x] إنشاء `rust/Cargo.toml` كـ workspace للأعضاء `crates/*` و`apps/server`، مع `rust-toolchain.toml` و`.gitignore` لـ `target/`.
- [x] إنشاء `rust/docker-compose.yml` لPostgreSQL على المنفذ 5433، و`scripts/dev.sh` و`scripts/test.sh` يضبطان `DATABASE_URL` والوكيل المحلي عند الحاجة.
- [x] التحقق: `cargo metadata --no-deps` ينجح، و`docker compose -f rust/docker-compose.yml config` ينجح. (الناتج: `METADATA_OK` / `COMPOSE_OK`)

**Dependencies:** لا شيء
**Files:** `rust/Cargo.toml`, `rust/rust-toolchain.toml`, `rust/.gitignore`, `rust/docker-compose.yml`, `rust/scripts/*.sh`

### 2. انواع المال والخطأ في `domain` (RED أولاً) · S — منجز

- [x] كتابة اختبارات وحدة فاشلة لـ `Money`: الجمع، الفيض، الصفر، والسلبية. (RED: `unresolved import ros_domain::Money`)
- [x] تنفيذ `Money` و`DomainError` حتى تمرّ الاختبارات.
- [x] التحقق: `cargo test -p ros-domain` أخضر (4 اختبارات).

**Dependencies:** 1
**Files:** `rust/crates/domain/Cargo.toml`, `rust/crates/domain/src/lib.rs`, `rust/crates/domain/src/money.rs`

### 3. اتصال DB والهجرة الأولى + `/health` (RED أولاً) · M — منجز

- [x] اختبار تكامل فاشل يطلب `GET /health` ويتوقع `{"status":"ok","db":"up"}`. (RED: `unresolved import ros_db::build_pool`)
- [x] إعداد `config` و`tracing` و`ApiError`، واتصال `diesel-async` مع تطبيق الهجرة `0001_init` عند الإقلاع.
- [x] التحقق: `cargo test -p ros-tests --test health` أخضر على PostgreSQL حقيقي (1 اختبار). المهاجر الآن غير متزامن بالكامل لتجنّب `libpq` و`block_in_place`.

**Dependencies:** 2
**Files:** `rust/crates/db/*`, `rust/crates/api/src/{lib.rs,config.rs,error.rs,health.rs}`, `rust/apps/server/src/main.rs`, `rust/tests/health.rs`

---

## P1 — الهوية

### 4. إعداد المطعم وأول مستخدم (RED أولاً) ·  — منجز

- [x] اختبار فاشل: `POST /setup` ينشئ المطعم والمستخدم الأول مرة واحدة، ثم 409 عند التكرار.
- [x] هجرة `0002_identity` للجداول `restaurants`,`users`,`audit_log` مع مشغّلات تمنع تعديل `audit_log`.
- [x] تنفيذ `POST /setup` مع تجزئة PIN بـ argon2 مع `tenant_id`/`branch_id`.

**Dependencies:** 3
**Files:** `rust/crates/db/migrations/0002_*`, `rust/crates/db/src/schema.rs`, `rust/crates/api/src/setup.rs`, `rust/tests/setup.rs`

### 5. تسجيل الدخول والجلسة (RED أولاً) ·  — منجز

- [x] اختبار فاشل: PIN صحيح يُصدر كوكي HttpOnly؛ PIN خاطئ 401؛ 5 محاولات تُقفل 15 دقيقة.
- [x] تنفيذ `/auth/login` باستخدام `actix-session` + جدول `sessions`، وتحديث عدّاد المحاولات داخل UPDATE ذري.

**Dependencies:** 4
**Files:** `rust/crates/api/src/auth.rs`, `rust/crates/db/src/repositories/sessions.rs`, `rust/tests/login.rs`

### 6. حارس الصلاحيات برفض افتراضي (RED أولاً) ·  — منجز

- [x] اختبار فاشل: مسار بلا صلاحية يُرفض 403؛ مسار بصلاحية `catalog:read` يمرّ؛ المستخدم مقفل يُرفض 401.
- [x] تنفيذ مستخرج `Require("perm")` يقرأ الصلاحيات من DB في كل طلب، ويطبّق على كل مسار.

**Dependencies:** 5
**Files:** `rust/crates/api/src/auth_guard.rs`, `rust/crates/api/src/app.rs`, `rust/tests/rbac.rs`

---

## P2 — الكتالوج

### 7. الفئات والأصناف (RED أولاً) ·  — منجز

- [x] اختبارات فاشلة لإنشاء فئة وصنف وقراءتهما، ورفض سعر سالب، ورفض اسم فارغ.
- [x] هجرة `0003_catalog` وتنفيذ `GET/POST /catalog/categories` و`/catalog/items` بالصلاحيات.

**Dependencies:** 6
**Files:** `rust/crates/db/migrations/0003_*`, `rust/crates/db/src/repositories/catalog.rs`, `rust/crates/api/src/catalog.rs`, `rust/tests/catalog.rs`

---

## P3 — الطلبات

### 8. محرك التسعير وحالة الطلب (RED أولاً) ·  — منجز

- [x] اختبارات وحدة فاشلة: سعر الصنف × الكمية، ضريبة قابلة للضبط، الفيض، وانتقالات حالة غير مسموحة.
- [x] تنفيذ `pricing` و`OrderState` في `domain` دون Actix/Diesel.

**Dependencies:** 2
**Files:** `rust/crates/domain/src/pricing.rs`, `rust/crates/domain/src/order_state.rs`

### 9. إنشاء الطلب ولقطة السعر (RED أولاً) ·  — منجز

- [x] اختبار فاشل: `POST /orders` ينشئ طلباً، يخزّن سعراً لحظة البيع، ويكتب سطر `audit_log` في نفس المعاملة.
- [x] هجرة `0004_orders` وتنفيذ المسار مع `Require("orders:create")`.

**Dependencies:** 7, 8
**Files:** `rust/crates/db/migrations/0004_*`, `rust/crates/db/src/repositories/orders.rs`, `rust/crates/api/src/orders.rs`, `rust/tests/orders.rs`

### 10. إرسال الطلب للمطبخ (RED أولاً) ·  — منجز

- [x] اختبار فاشل: `POST /orders/{id}/submit` يغيّر الحالة ويُدخل صفاً في طابور المطبخ داخل معاملة واحدة.
- [x] تنفيذ المسار ومنع الإرسال المكرّر (409).

**Dependencies:** 9
**Files:** `rust/crates/api/src/orders.rs`, `rust/crates/db/src/repositories/orders.rs`, `rust/tests/orders.rs`

---

## P4 — المطبخ

### 11. طابور المطبخ والانتقالات (RED أولاً) ·  — منجز

- [x] اختبارات فاشلة: `GET /kitchen/queue` يعرض الصفوف حسب المحطة؛ `fire` ثم `complete` بترتيب صحيح؛ `complete` قبل `fire` يُرفض 409.
- [x] هجرة `0005_kitchen` وتنفيذ المسارات مع `Require("kitchen:manage")`.

**Dependencies:** 10
**Files:** `rust/crates/db/migrations/0005_*`, `rust/crates/api/src/kitchen.rs`, `rust/tests/kitchen.rs`

---

## P5 — الدفع

### 12. إغلاق الطلب والقيد المتوازن (RED أولاً) ·  — منجز

- [x] اختبار فاشل: `POST /orders/{id}/pay` يغلق الطلب، ويكتب قيد مدين/دائن متوازنين، وسطر audit، داخل معاملة واحدة؛ الدفع المكرّر 409.
- [x] هجرة `0006_payment` وتنفيذ المسار مع `Require("payments:create")`.

**Dependencies:** 11
**Files:** `rust/crates/db/migrations/0006_*`, `rust/crates/db/src/repositories/ledger.rs`, `rust/crates/api/src/payment.rs`, `rust/tests/payment.rs`

---

## P6 — البوابات والتوثيق

### 13. سكربت الدخان وتقرير النتائج · S — منجز

- [x] `scripts/smoke.sh` ينفّذ المسار الكامل على خادم فعلي عبر `curl` ويفشل عند أي انحراف.
- [x] تشغيل `cargo test --workspace`، `clippy -D warnings`، `fmt --check`، `smoke.sh` وتسجيل الناتج الفعلي في `rust/docs/VERIFICATION.md`.

**Dependencies:** 12
**Files:** `rust/scripts/smoke.sh`, `rust/docs/VERIFICATION.md`
