# Tasks: الواجهة الموازية الكاملة — V1 (معدّل)

الحالة: `[ ]` لم يبدأ، `[~]` جارٍ، `[x]` منجز. RED → GREEN → refactor. لا تعديل على `apps/` أو `packages/`.

> **بوابة:** لا تبدأ مرحلة قبل خضرة السابقة: `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --all -- --check` (+ `npm --prefix rust/web test` و`build` عند وجود web).

## P0 — الأساس

- [x] **P0.1 (S) scope مزدوج `/api/v1`**
  - قبول: اختبارات M1 خضراء؛ `/api/v1/health` يعيد نفس الاستجابة.
  - تحقق: `cargo test --manifest-path rust/Cargo.toml -p ros-tests`
  - ملفات: `rust/crates/api/src/app.rs`, `rust/tests/tests/health.rs`

- [x] **P0.2 (M) scaffold `rust/web`**
  - Vite+React19+TS+Tailwind4+RQ+router+Zod+Vitest؛ alias قراءة فقط لـ `@ros/ui`,`@ros/shared/permissions`.
  - تحقق: `npm --prefix rust/web test && npm --prefix rust/web run build`
  - ملفات: `rust/web/*`

- [x] **P0.3 (S) api-client + ApiError + SSE shell**
  - `/api/v1` prefix، Zod parse، `ApiError` موحّد، SSE reconnect/invalidate.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P0.2. ملفات: `rust/web/src/app/*`

## P1 — الهوية وRBAC

- [x] **P1.1 (M) مخطط RBAC في Rust**
  - جداول roles/role_permissions/users تدعم 44 مفتاحاً وأدواراً مدمجة؛ seed عند setup؛ رفض افتراضي.
  - تحقق: `cargo test -p ros-tests --test rbac`
  - اعتماد: P0.1. ملفات: `rust/crates/db/migrations/0007_rbac/*`, `rust/crates/api/src/auth_guard.rs`

- [x] **P1.2 (M) Auth endpoints متوافقة**
  - `/api/v1/auth/pin`, `/auth/password`, `/auth/me`, `/auth/logout`, `/setup`; جلسة HttpOnly؛ إبقاء `/auth/login`,`/whoami` للتوافق.
  - تحقق: `cargo test -p ros-tests --test login --test setup --test rbac`
  - اعتماد: P1.1. ملفات: `rust/crates/api/src/{auth.rs,setup.rs,app.rs}`, `rust/crates/db/repositories/identity.rs`

- [x] **P1.3 (M) Users/Roles API**
  - `GET/POST/PATCH /users`, `POST /users/{id}/pin/reset`, `GET /roles` مع صلاحيات users.write/roles.write.
  - تحقق: `cargo test -p ros-tests --test users`
  - اعتماد: P1.1. ملفات: `rust/crates/api/src/users.rs`, `rust/crates/db/src/repositories/users.rs`

- [x] **P1.4 (M) شاشات Setup/Login**
  - `/setup`, `/login`، PIN/كلمة مرور، ar/fr، إعادة توجيه حسب الدور.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P0.3,P1.2. ملفات: `rust/web/src/surfaces/{setup,login}/**`, `features/auth/**`

## P2 — الكتالوج والقائمة

- [x] **P2.1 (M) Categories/Items/Tax/Stations API**
  - CRUD + archived + availability + أسماء ثنائية `{ar,fr}` + أسعار/نسب بالسنتيم/bps.
  - تحقق: `cargo test -p ros-tests --test catalog_core` — 4/4 أخضر (2026-11-30)
  - اعتماد: P1.1. ملفات: `migrations/0010_catalog_full/*` (0008/0009 مشغولان مسبقاً)، `api/src/catalog.rs`، `repositories/catalog.rs`
  - إضافات: حارس `CatalogItemPatch` (catalog.write أو availability.write للتوفر فقط)؛ إصلاح جذري لدخول PIN: المطابقة ضد كل المستخدمين النشطين بدل أول صف (كان يمنع دخول غير المالك)

- [x] **P2.2 (M) Modifiers/Combos API**
  - modifier-groups/options، combos، تحقق صلاحيات catalog.*.
  - تحقق: `cargo test -p ros-tests --test catalog_modifiers` — 4/4 أخضر (2026-11-30)
  - اعتماد: P2.1. ملفات: `migrations/0011_modifier_combos/*`، `api/src/catalog_modifiers.rs`، `api/src/serde_utils.rs`، `repositories/modifiers.rs`
  - إضافات: ربط المجموعات بالأصناف عبر `PUT /catalog/items/{id}/modifier-groups` (استبدال كامل، ترتيب المصفوفة هو الترتيب المعروض)؛ `required` يُشتق من `min_select >= 1`؛ PATCH المجموعة يتحقق من min/max بعد الدمج؛ إصلاح جذري لمسح الحقول بـ `null` (ثغرة serde في `Option<Option<T>>` شملت P2.1 أيضاً — اختبار المسح أُضيف إلى catalog_core)

- [x] **P2.3 (S) Menu + Uploads**
  - `GET /menu`, `POST /uploads`, `GET /uploads/{file}` (WebP ≤2MB).
  - تحقق: `cargo test -p ros-tests --test menu_upload` — 6/6 أخضر (2026-12-01)
  - اعتماد: P2.1. ملفات: `api/src/{menu.rs,uploads.rs}`
  - إضافات: `/menu` لقطة POS مجمّعة (أقسام غير مؤرشفة بترتيب position + أصنافها غير
    المؤرشفة مع `available` للتعتيم عند العميل)؛ الرفع multipart بسقف 2MiB أثناء
    التدفق مع تحقق RIFF/WEBP السحري، تخزين على القرص تحت `ROS_UPLOAD_DIR`
    (افتراضياً `./uploads`)، خدمة الملفات لأي جلسة مصادقة مع رفض الأسماء المشوهة
    (400) والملفات المفقودة (404)، وتدقيق `upload.create` في نفس المعاملة.

- [x] **P2.4 (M) شاشات Admin Catalog**
  - catalog, item editor, modifiers, combos متصلة بـ Rust.
  - تقدم 2026-11-30: **نواة الكتالوج مكتوبة وشغالة** — `CatalogScreen` على `/admin` (+alias `/catalog`)
    بتبويبات أقسام/محطات/أصناف: إنشاء (أسماء ثنائية، position، سعر بالسنتيم، ضريبة % ↔ bps)،
    تبديل التوفر (`availability.write`)، أرشفة، زر إعادة تحميل، رسائل خطأ 409/400 معروضة عبر `role="alert"`؛
    `features/catalog/{schemas,api}.ts` (Zod + mappers snake_case)؛ `toApiError` يفهم `{"error":"..."}` النصي؛
    placeholders لـ `/pos`,`/waiter`,`/kds`؛ i18n ar/fr كامل للشاشة.
    تحقق فعلي: `vitest run` **66/66** (28 جديدة)، `tsc --noEmit` نظيف، `vite build` ناجح،
    دخان حقيقي `SMOKE_OK` يشمل مسار P2.1 (انظر VERIFICATION — قسم V2).
  - مكمّلات 2026-11-30: محرر صنف كامل (PATCH الاسم والأسماء الثنائية والسعر والضريبة والقسم والمحطة والتوفر)،
    تبويب الإضافات لإنشاء مجموعات الخيارات والإقترانات بحدود الاختيار، وتبويب الكومبوهات لإنشاء كومبو بسطر صنف وكمية.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P2.1-P2.3,P1.4. ملفات: `web/src/surfaces/catalog/**`, `web/src/features/catalog/**`

## P3 — الطلبات والدفع

- [x] **P3.1 (M) Orders core API**
  - `POST /orders` (idempotencyKey), `GET /orders`, `GET /orders/{id}`, `POST /orders/quote`, `POST /orders/{id}/pay`.
  - تحقق: `cargo test -p ros-tests --test orders_core`
  - اعتماد: P2.3,P1.1. ملفات: `migrations/0009_orders_full/*`, `api/src/orders.rs`

- [x] **P3.2 (M) Orders ops API**
  - `split/void/refund/reprint/complete` مع audit وصلاحيات orders.*.
  - تحقق: `cargo test -p ros-tests --test orders_ops`
  - اعتماد: P3.1. ملفات: `api/src/orders_ops.rs`

- [x] **P3.3 (M) شاشة POS**
  - سلة، option window، payment، orders panel؛ `/menu` + `/orders`.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P3.1,P3.2,P1.4. ملفات: `rust/web/src/surfaces/pos/**`, `features/cart/**`

- [x] **P3.4 (S) شاشة Waiter**
  - `/waiter` بصلاحية waiter/owner.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P3.1. ملفات: `rust/web/src/surfaces/waiter/**`

## P4 — المطبخ والنداء

- [ ] **P4.1 (M) KDS/Board Rust API**
  - `/kds/devices/{id}`, `/kds/orders`, `/kds/bump`, `/kds/recall`, `PATCH /orders/{id}/lines/{lineId}`, `/board`.
  - تحقق: `cargo test -p ros-tests --test kds`
  - اعتماد: P3.1. ملفات: `migrations/0010_kitchen_full/*`, `api/src/{kds.rs,board.rs}`

- [ ] **P4.2 (S) SSE realtime**
  - أحداث `order.created/updated/ready/voided`, `line.updated`, `shift.updated`, `print.status`, `availability.changed`؛ تنبيه فقط.
  - تحقق: `cargo test -p ros-tests --test sse`
  - اعتماد: P4.1,P3.1. ملفات: `api/src/sse.rs`, `web/src/app/use-sse.ts`

- [ ] **P4.3 (M) شاشات KDS وBoard**
  - مؤقت ألوان، صوت، fullscreen، SSE invalidation.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P4.1,P4.2. ملفات: `rust/web/src/surfaces/{kds,board}/**`

## P5 — الإعدادات والورديات والطباعة

- [ ] **P5.1 (M) Settings Rust API**
  - branches/current/settings, tender-types, printers, kds-devices, branches.
  - تحقق: `cargo test -p ros-tests --test settings`
  - اعتماد: P1.1. ملفات: `migrations/0011_settings/*`, `api/src/settings.rs`

- [ ] **P5.2 (M) Shifts/Cash/Drawer API**
  - current/open/close/force-close, cash-movements, drawer/open, x-report, print-x.
  - تحقق: `cargo test -p ros-tests --test shifts`
  - اعتماد: P5.1,P3.1. ملفات: `migrations/0012_shifts/*`, `api/src/shifts.rs`

- [ ] **P5.3 (S) Print jobs API (tcp/dummy)**
  - print-jobs, printer test, print-x enqueue؛ حدث `print.status`.
  - تحقق: `cargo test -p ros-tests --test printing`
  - اعتماد: P5.1,P5.2. ملفات: `migrations/0013_printing/*`, `api/src/printing.rs`

- [ ] **P5.4 (M) شاشات Settings + Shift Dialog**
  - صفحة الإعدادات الكاملة وحوار الوردية في POS.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P5.1-P5.3,P3.3. ملفات: `rust/web/src/surfaces/admin/settings/**`, `pos/shift/**`

## P6 — الصالة والتقارير

- [ ] **P6.1 (M) Floor API + شاشة**
  - zones/tables/open/close، خريطة طاولات.
  - تحقق: `cargo test -p ros-tests --test floor && npm --prefix rust/web test`
  - اعتماد: P3.1. ملفات: `migrations/0014_floor/*`, `api/src/floor.rs`, `surfaces/waiter|floor/**`

- [ ] **P6.2 (M) Users Admin UI**
  - قائمة/إنشاء/تعديل/إعادة PIN، عرض الأدوار.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P1.3. ملفات: `rust/web/src/surfaces/admin/users/**`

- [ ] **P6.3 (M) Reports/Audit API + Export**
  - sales/vat/adjustments/tenders, audit-logs, export CSV/XLSX/PDF.
  - تحقق: `cargo test -p ros-tests --test reports`
  - اعتماد: P3.1,P5.2. ملفات: `migrations/0015_reporting/*`, `api/src/reports.rs`

- [ ] **P6.4 (M) شاشات Reports/Audit**
  - فلاتر تاريخ/فرع/مستخدم/إجراء، تنزيل.
  - تحقق: `npm --prefix rust/web test`
  - اعتماد: P6.3. ملفات: `rust/web/src/surfaces/admin/{reports,audit}/**`

## P7 — Electron والتحقق النهائي (بعد P0-P6)

- [ ] **P7.1 (M) `rust/desktop` Electron**
  - يشغّل `ros-server`، ينتظر `/api/v1/health`، يحمّل web dist/dev URL؛ preload محدود؛ لا لمس `apps/desktop`.
  - تحقق: build/run يدوي موثق.
  - اعتماد: P0-P6 خضراء. ملفات: `rust/desktop/*`

- [ ] **P7.2 (M) Playwright E2E + smoke-full**
  - تغطية setup/login/catalog/order/kitchen/pay + POS/KDS/board/admin.
  - تحقق: `npm --prefix rust/web run e2e && ./rust/scripts/smoke-full.sh`
  - اعتماد: P7.1. ملفات: `rust/web/e2e/*`, `rust/scripts/smoke-full.sh`

- [ ] **P7.3 (S) VERIFICATION وتأكيد النطاق**
  - تسجيل نتائج فعلية؛ تأكيد `git status` لا يظهر تعديلات تحت `apps/` أو `packages/`.
  - تحقق: `rust/docs/VERIFICATION.md` محدّث.
  - اعتماد: P7.2.