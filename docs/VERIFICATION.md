# سجل التحقق — نسخة Rust الموازية (M1)

التاريخ: 2026-11-30
البيئة: `rustc 1.100.1`, `cargo 1.100.1`, PostgreSQL 19 عبر `docker compose` على `127.0.0.1:5433`.
المتغيرات المستخدمة: `DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros`، ووكيل CONNECT محلي
`HTTPS_PROXY=HTTP_PROXY=http://127.0.0.1:8899` عند الحاجة للشبكة.

## النتائج الفعلية

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| تنسيق | `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` | `FMT_OK` |
| جودة الكود | `cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings` | `Finished dev profile` بلا أخطاء |
| كل الاختبارات | `cargo test --manifest-path rust/Cargo.toml --workspace` | **34 ناجحاً، 0 فاشلاً** |
| اختبار الدخان | `./rust/scripts/smoke.sh` | `SMOKE_OK` |
| إعداد Docker | `docker compose -f rust/docker-compose.yml config --quiet` | `COMPOSE_OK` |

تفصيل الاختبارات: `ros-domain` 22 (money 4، pricing 12، order_state 6)،
واختبارات التكامل 12: health 1، setup 1، login 2، rbac 2، catalog 2، orders 2، kitchen 1، payment 1.

## ما يغطيه الدخان فعلياً

خادم Actix حقيقي على `127.0.0.1:3011` مقابل قاعدة `ros_smoke` المنشأة حديثاً:
`GET /health` ← `POST /setup` ← رفض التكرار 409 ← `POST /auth/login` (كوكي HttpOnly) ←
`POST /catalog/items` ← `POST /orders` (لقطة سعر، المجموع 2500 سنت) ← `POST /orders/{id}/submit` ←
`GET /kitchen/queue` ← `fire` ← `complete` ← `POST /orders/{id}/pay` ← رفض الدفع المكرر 409.

## ملاحظات

- لم يُجرَ أي `git commit` بطلب المستخدم.
- لم تُعدّل أي ملف من نسخة TypeScript؛ كل الإضافات تحت `rust/`.
- تتبّع `audit_log` داخل نفس المعاملة، والقيود الدفترية متوازنة (مدين = دائن = 1750 سنت في اختبار الدفع).
- الضريبة افتراضاً 0% (`tax_rate_bps = 0`) وقابلة للضبط في جدول `restaurants`.

---

# سجل التحقق — الواجهة الموازية V1 (جارٍ)

التاريخ: 2026-11-30
البيئة: `rustc 1.100.1`، PostgreSQL 19.0 ثنائيات مستقلة على `127.0.0.1:5433` (بلا docker)،
`node v24.22.3` / `npm 11.19.1`.

## V1 — P1.3 و P1.4 (هذه الجلسة)

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| تنسيق | `cargo fmt --all -- --check` | نظيف |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف بعد إصلاح `too_many_arguments` في `update_user` (بنية `UpdateUser` جديدة) |
| كل اختبارات Rust | `cargo test --workspace` | **36 ناجحاً، 0 فاشل** (منها `users.rs` — P1.3) |
| اختبارات الويب | `npm --prefix web test` | **28 ناجحاً، 0 فاشل** (منها 23 جديدة لـ P1.4) |
| فحص الأنواع | `npm --prefix web run typecheck` | نظيف بعد تخفيض `lib` من `es2025` إلى `es2024` (غير مدعوم في TS 5.9) |
| بناء الويب | `npm --prefix web run build` | نجح (`dist/` ~486KB) |
| دخان حقيقي موسّع | خادم فعلي على `127.0.0.1:3011` مقابل `ros_smoke` | `SMOKE_OK` |

تفصيل دخان V1: `GET /health` و `/api/v1/health` ← `POST /api/v1/setup` (snake_case) ← رفض التكرار 409 ←
`POST /api/v1/auth/pin` (كوكي HttpOnly، مغلف camelCase) ← `GET /api/v1/auth/me` ← رفض PIN 401 ←
`POST /auth/logout` ثم `me` يرفض 401 ← إعادة دخول ← `GET /api/v1/roles` (owner) ← `GET /api/v1/users` بلا جلسة يرفض 401.

ملفات P1.4 الجديدة: `web/src/features/auth/{schemas,session}.ts` (+اختباراتها)،
`web/src/surfaces/{setup,login}/{SetupScreen,LoginScreen}.tsx` (+اختباراتها)، `web/src/app/i18n.ts` (ar/fr + RTL)؛
المسارات في `web/src/app/router.tsx` أصبحت تعرض الشاشتين الفعليتين.

إصلاحات ضرورية لتشغيل الويب مستقلاً عن المونوريبو (النسخة المرفوعة تفتقد `packages/`):
حذف تبعيتَي `file:../../packages/*` من `web/package.json` (غير مستخدمتين في الكود حتى الآن؛
aliases في `vite.config.ts` تبقى بلا ضرر)، وإضافة `@testing-library/user-event` كأداة اختبار.

ملاحظة تشغيلية: `scripts/smoke.sh` الأصلي يتطلب docker؛ في بيئات بلا docker يمكن تكرار تسلسل الدخان أعلاه يدوياً
بأي خادم PostgreSQL على `127.0.0.1:5433`.

## V1 — P2.1 (هذه الجلسة، تتمة 2026-11-30)

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات catalog_core الجديدة | `cargo test -p ros-tests --test catalog_core` | **4/4 أخضر** (RED أولاً ثم GREEN) |
| كل الاختبارات | `cargo test --workspace` | **40 ناجحاً، 0 فاشل** (36 سابقة + 4 جديدة) |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف (بعد إصلاح collapsible_if) |
| التنسيق | `cargo fmt --all -- --check` | نظيف |

مفاتيح P2.1:

- هجرة `0010_catalog_full`: أعمدة ثنائية اللغة (`name_ar/name_fr`)، `position`، `archived`، `available`،
  `tax_rate_bps` (0..10000 مع CHECK)، `station_id`، جدول `stations`، فهارس جزئية للمقارئ غير المؤرشفة. ترقيم 0010 لأن 0008/0009 مشغولان.
- واجهة كاملة: CRUD للفئات/الأصناف/المحطات مع GET مفرد، أرشفة ناعمة عبر DELETE، `?include_archived=true`،
  قبول snake_case (M1) و camelCase (TS) على المدخلات عبر serde aliases.
- RBAC: القراءة `catalog.read`؛ الكتابة `catalog.write`؛ و`PATCH /catalog/items/{id}` يقبل
  `availability.write` لتعديل `available` فقط (حارس `CatalogItemPatch` الجديد) — مطابق لأدوار cashier الم seeded.
- إصلاح جذري خارج نطاق المهمة لكنه ضروري: `login_handler` كان يطابق PIN ضد "أول مستخدم" فقط
  (`find_login_user` بـ `.first`) — أصبح يطابق ضد كل المستخدمين النشطين (`find_active_login_users`)
  مع الحفاظ على قفل المحاولات الفاشلة. اختبارات M1 للقفل والدخول ما تزال خضراء.
- كل الكتابات تسجل audit داخل نفس المعاملة؛ كل الاستعلامات مقيدة بـ tenant_id + branch_id.

## V1 — P2.2 (هذه الجلسة، تتمة 2026-11-30)

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات catalog_modifiers الجديدة | `cargo test -p ros-tests --test catalog_modifiers` | **4/4 أخضر** (RED أولاً: 4/4 فاشلة 404 ثم GREEN) |
| اختبار مسح الحقول بـ null (catalog_core) | `cargo test -p ros-tests --test catalog_core` | **4/4 أخضر** بعد إضافة تحقق المسح |
| كل الاختبارات | `cargo test --workspace` | **44 ناجحاً، 0 فاشل** (40 سابقة + 4 جديدة) |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف (بعد إصلاح useless_format في الاختبار) |
| التنسيق | `cargo fmt --all -- --check` | نظيف |
| دخان حقيقي موسّع | خادم فعلي على `127.0.0.1:3011` مقابل `ros_smoke` جديدة (11 هجرة من الصفر) | `SMOKE_OK` |

تفصيل دخان P2.2: إنشاء مجموعة خيارات (camelCase، `required:true` مشتق) ← خيار بفرق سعر 200 ←
المجموعة الواحدة تتضمّن الخيار ← ربط بالمخزون `PUT /items/{id}/modifier-groups` ← قراءة مجموعات الصنف
← إنشاء كومبو بسطرين و `PATCH` لسعره ← إنشاء مجموعة بلا جلسة يرفض 401.

مفاتيح P2.2:

- هجرة `0011_modifier_combos`: `modifier_groups` (min/max مع CHECK متقاطع، أسماء ثنائية، position، archived)،
  `modifier_options` (price_delta_cents >= 0، available، archived)، `item_modifier_groups` (PK مركب + position)،
  `combos` (سعر كلي بالسنتيم + tax_rate_bps 0..10000)، `combo_items` (quantity >= 1). إضافية بالكامل — لا تمس البيانات القديمة.
- واجهات: CRUD كامل للمجموعات/الخيارات/الكومبوهات + `GET/PUT /catalog/items/{id}/modifier-groups`
  (قراءة نموذج POS: مجموعات وخيارات غير مؤرشفة وغير متوقفة فقط؛ PUT استبدال كامل وترتيب المصفوفة هو position).
- `required` حقل مشتق في الاستجابة (`min_select >= 1`) وليس عموداً — يمنع تناقض الحالة.
- PATCH المجموعة يحمّل الحالة الحالية أولاً ويتحقق من min/max بعد الدمج فلا يمرّ رقعة جزئية متناقضة.
- `ComboItemInput`: quantity افتراض 1، منع التكرار، رفض القوائم الفارغة، أصناف مجهولة → 404.
- RBAC: قراءة `catalog.read` وكتابة `catalog.write` على كل نقاط P2.2؛ audit داخل نفس المعاملة لكل كتابة.
- **إصلاح جذري مشترك**: serde يحوّل JSON null مباشرة إلى `None` الخارجي في `Option<Option<T>>`،
  فكان المسح الموثق (`Some(None)`) لا يعمل أبداً — ولا في P2.1 أيضاً. الحل وحدة `api/src/serde_utils.rs`
  (`deserialize_some`) مطبقة على كل الحقول القابلة للمسح في P2.1 وP2.2، مع تحقق انحداري في catalog_core
  (`{"name_ar": null}` يمسح وابقاء باقي الحقول).
- **ملاحظة تركيب Actix**: نطاقان متجاوران بنفس البادئة `/catalog` لا يعملان — الطلب يدخل الأول ويحسم 404
  دون الوصول للثاني. الموارد الجديدة مدموجة في نطاق `catalog::scope()` نفسه عبر `.configure(register)`.

---

# سجل التحقق — واجهة الويب للكتالوج V2 (P2.1) وإصلاح تعارض الأسماء

التاريخ: 2026-11-30
البيئة: `rustc 1.100.1`، PostgreSQL 19.0 ثنائيات مستقلة على `127.0.0.1:5433` (بلا docker)،
`node v24.22.3` / `npm 11.19.1` (مع ملاحظة أن `web/node_modules` يُحذف دورياً من بيئة العمل،
فأُعيد تثبيته مع كل بوابة — `npm install --include=dev` من ذاكرة npm السريعة).

## المنهجية المتبعة (RED → GREEN)

1. **RED (الويب)**: 28 اختباراً جديداً كُتبت أولاً وفشلت كلها لغياب الوحدات:
   `features/catalog/schemas.test.ts` (15)، `features/catalog/api.test.ts` (10)،
   `surfaces/catalog/CatalogScreen.test.tsx` (6)، `app/router.test.tsx` (3).
2. **RED (الخلفية)**: الدخان الحقيقي كشف أن تكرار اسم قسم يعيد **500** بدل 409؛
   أضيف اختبار `duplicate_names_conflict_with_409` إلى `tests/tests/catalog_core.rs`
   وأكد الفشل (`left: 500, right: 409`) قبل أي إصلاح.
3. **GREEN (الويب)**: تنفيذ `features/catalog/{schemas,api}.ts` + `surfaces/catalog/CatalogScreen.tsx`
   + توسيع `i18n.ts` (ar/fr) + `router.tsx` (تصدير `routes`، `/admin` و`/catalog` تستضيفان لوحة الكتالوج،
   placeholders لـ `/pos` و`/waiter` و`/kds`) + تفرعة `toApiError` لتظريف ظرف الخطأ النصي `{"error":"..."}` الصادر عن Rust.
4. **GREEN (الخلفية)**: `impl From<diesel::result::Error> for DbError` في `crates/db/src/lib.rs`
   يحوّل `DatabaseErrorKind::UniqueViolation` إلى `DbError::Conflict` (فأي تكرار فرادة في أي مستودع
   يعيد 409 بدل 500) مع إزالة `#[from]` من متغيّر `Query` لتجنب تعارض الـ impl.

## النتائج الفعلية

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| كل اختبارات Rust | `cargo test --workspace` | **45 ناجحاً، 0 فاشل** (44 سابقة + `duplicate_names_conflict_with_409`) |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف (بعد تطبيق اقتراح `collapsible_if` على let-chains) |
| التنسيق | `cargo fmt --all -- --check` | نظيف |
| اختبارات الويب | `vitest run` | **66 ناجحاً، 0 فاشل** (38 سابقة + 28 جديدة للكتالوج) |
| فحص الأنواع | `tsc --noEmit` | نظيف بعد الإصلاح (التقط استيراد `archiveStation` المفقود فعلاً قبل البناء) |
| بناء الويب | `vite build` | نجح (~505KB، تحذير حجم chunk غير مانع) |
| دخان حقيقي موسّع | خادم فعلي على `127.0.0.1:3011` مقابل `ros_smoke` جديدة (11 هجرة) | `SMOKE_OK` |

## تفصيل دخان P2.1 المضاف إلى السكربت

إنشاء قسم بأسماء ثنائية + position ← تكرار الاسم يرفض **409** ← PATCH (position + name_fr) ←
محطة مططب bilingual ← صنف بـ categoryId/stationId/priceCents/taxRateBps (camelCase من الويب) ←
`taxRateBps: 10001` يرفض 400 ← تبديل التوفر `PATCH {"available":false}` ← أرشفة القسم (DELETE) ←
قراءة فردية للمؤرشف تعيد 200 مع `archived:true` ← القائمة الافتراضية تخفيه و`?include_archived=true` تكشفه ←
قراءة كتالوج بلا جلسة ترفض 401 — ثم تتكمل أقسام P2.2 السابقة كلها بنجاح.

## مفاتيح هذه الجلسة

- **عقد الأرشفة الناعمة**: DELETE = تعيين `archived` وليس حذفاً؛ الصف المؤرشف يظل مقروءاً فردياً (200)،
  والقوائم فقط هي التي تخفيه افتراضياً. أول نسخة من تأكيد الدخان افترضت 404 وصُححت لتطابق العقد
  (الموثق أصلاً في اختبار `catalog_core` — "archived item readable").
- **الويب camelCase ↔ الخلفية snake_case**: نماذج الإدخال بالواجهة `taxRatePct` (0..100 بفواصل عشرية)
  وتحوّل إلى `tax_rate_bps` عبر `taxPercentToBps` (1250 bps ↔ 12.5%) مع اختبارات تقريب صريحة؛
  `priceCents` تُرسل كما هي (سنتات صحيحة فقط، لا أعداد عشرية على النقود).
- **إخفاء الأعلام**: أعمدة الاختيارية بلا قيمة لا تُسلسل من Rust (`skip_serializing_if`)،
  لذا schemas الويب تعرفها كـ `optional` وليس nullable.
- **إصلاحان لاختبارات الويب**: نص الصف كان منكسراً بين عقدتين (`Drinks` + ` — مشروبات`) ففُصل الاسم
  في عنصره الخاص، وأزرار التبويبات تُستعلم بـ `role="tab"` لا `button`.
- **ملاحظة بيئة**: روابط الرموز `web/node_modules` تُنظف دورياً في بيئة العمل؛ كل بوابة شُغّلت
  بنمط «تثبيت ثم تشغيل في الأمر نفسه» والسجلات محفوظة تحت `/tmp` (`vitest.log`, `vite-build.log`).

---

# سجل التحقق — P2.3 Menu + Uploads

التاريخ: 2026-12-01
البيئة: `rustc 1.100.1`، PostgreSQL 15.18 ثنائيات مستقلة على `127.0.0.1:5433` (بلا docker)،
`DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros`.

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات menu_upload الجديدة | `cargo test -p ros-tests --test menu_upload` | **6/6 أخضر** (RED أولاً: 6/6 فاشلة 404 ثم GREEN) |
| كل الاختبارات | `cargo test --workspace` | **51 ناجحاً، 0 فاشل** (45 سابقة + 6 جديدة) |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف |
| التنسيق | `cargo fmt --all -- --check` | نظيف |
| دخان حقيقي | خادم فعلي على `127.0.0.1:3011` مقابل `ros_smoke` جديدة (11 هجرة) | `SMOKE_OK` |

تفصيل دخان P2.3: setup ← دخول PIN (كوكي HttpOnly) ← قسم bilingual + صنف ← `GET /api/v1/menu`
يعيد التجميع بترتيب position مع الأسماء الثنائية والأسعار/الضريبة ← رفع WebP صالح (201
مع `file` و`url`) ← `GET /api/v1/uploads/{file}` يعيد البايتات مطابقة مع `image/webp` ←
محتوى PNG مرفوض 400 ← قراءة بلا جلسة 401 ← ملف مفقود 404 ← قائمة بلا جلسة 401.

مفاتيح هذه الجلسة:

- **القائمة تركيب لا استعلام JOIN**: `GET /menu` يجمع `list_categories` + `list_items`
  الموجودين (غير المؤرشفة) ويرتب الأصناف تحت أقسامها؛ الأصناف بلا قسم لا تظهر.
- **سقف الرفع أثناء التدفق**: القراءة تتوقف فور تجاوز 2MiB فلا يُخزَّن ملف كامل في الذاكرة،
  ثم تحقق RIFF/WEBP السحري (12 بايتاً أولى) قبل الكتابة للقرص.
- **أسماء الملفات مولّدة فقط** (UUID4 + `.webp`)، و`GET` يرفض أي اسم لا يطابق النمط
  بـ 400 — لا مسار يمكن للطلب أن يتجاوز به مجلد الرفع.
- **التخزين على القرص** تحت `ROS_UPLOAD_DIR` (افتراضياً `./uploads`) ليبقى P2.3 بلا هجرة
  جديدة كما حددت المهمة؛ الرفع يسجل `upload.create` في audit_log.
- **صلاحيات**: قراءة القائمة `catalog.read`، الرفع `catalog.write`، قراءة الملفات أي جلسة
  مصادقة (تكفي عرض الصور داخل شاشات النظام المسجلة).
- إصلاحان في اختبارات RED الأولى: تمرير قيم JSON النصية كسلاسل (لا `Display` لقيمة
  serde) وترويسات `insert_header` تتطلب `( &str, &str )`.

---

# سجل التحقق — P3.1 Orders Core

التاريخ: 2026-11-30

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات P3.1 | `cargo test -p ros-tests --test orders_core` | **1/1 أخضر** |
| كل اختبارات Rust | `cargo test --workspace` | أخضر، ويتضمن اختبار P3.1 |
| جودة Rust | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف |
| تنسيق Rust | `cargo fmt --all -- --check` | نظيف |
| اختبارات الويب | `npm --prefix web test` | **72 ناجحاً، 0 فاشل** |
| فحص الأنواع والبناء | `npm --prefix web run typecheck && npm --prefix web run build` | نظيف والـdist نجح |

المخرجات المضافة:

- هجرة `0012_orders_full` تضيف مفتاح idempotency اختياري وفهرس فريد داخل tenant/branch.
- قبول `idempotencyKey` و`itemId` مع دعم snake_case الحالي.
- مسارات `/api/v1/orders/quote` و`GET /api/v1/orders` و`GET /api/v1/orders/{id}`.
- إنشاء الطلب يرجع 200 لنفس المفتاح و201 لأول إنشاء؛ الدفع المرتبط بـ `/orders/{id}/pay` موجود ويختبر حالة الدفع.

---

# سجل التحقق — P2.4 Admin Catalog Web

التاريخ: 2026-11-30

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات الويب | `npm --prefix web test` | **72 ناجحاً، 0 فاشل** |
| فحص الأنواع | `npm --prefix web run typecheck` | نظيف |
| بناء الويب | `npm --prefix web run build` | نجح (`dist/`) |

المخرجات المضافة:

- محرر صنف كامل في تبويب الأصناف عبر `PATCH /api/v1/catalog/items/{id}`.
- تبويب الإضافات لتحميل وإنشاء مجموعات التعديل والحد الأدنى والأقصى.
- تبويب الكومبوهات لإنشاء كومبو بسطر صنف وكمية والسعر والضريبة.
- تحديث مخططات Zod، محول snake_case، وعميل API المرتبط بنقاط Rust الموجودة.

---

# سجل التحقق — P3.3 POS Web

التاريخ: 2026-11-30

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات الويب | `npm --prefix web test` | **78 ناجحاً، 0 فاشل** |
| فحص الأنواع | `npm --prefix web run typecheck` | نظيف |
| بناء الويب | `npm --prefix web run build` | نجح (`dist/`) |

المخرجات المضافة:

- شاشة `/pos` تحمّل `/api/v1/menu` وتعرض الأصناف المتاحة وغير المتاحة.
- سلة عميل بصيغة سنتات صحيحة، جمع الكمية والإجمالي، وإنشاء طلب عبر `POST /api/v1/orders`.
- لوحة الطلبات تعرض الحالة والإجمالي، وزر الدفع ظاهر فقط لطلب بحالة `ready`.
- مخططات وعميل API للطلب والدفع، وروابط المسار `/pos` مختبرة عبر memory router.

---

# سجل التحقق — P3.4 شاشة النادل

التاريخ: 2026-11-30

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات الويب | `npm --prefix web test` | **80 ناجحاً، 0 فاشل** |
| فحص الأنواع | `npm --prefix web run typecheck` | نظيف |
| بناء الويب | `npm --prefix web run build` | نجح (`dist/`) |

المخرجات المضافة:

- شاشة `/waiter` بنية حقيقية بدلاً من placeholder.
- إدخال رقم الطاولة كسياق واجهة، وقائمة الأصناف وسلة طلب الطاولة.
- إرسال الطلب عبر `POST /api/v1/orders` وعرض الطلبات المرسلة.
- ربط المسار واختباره عبر memory router، مع نصوص ar/fr.
- ربط الطاولات الفعلي وبنية zones/tables مؤجل إلى P6 حسب خطة المشروع.

---

# سجل التحقق — P3.2 Orders Operations

التاريخ: 2026-11-30

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات P3.2 | `cargo test -p ros-tests --test orders_ops` | **1/1 أخضر** |
| كل اختبارات Rust | `cargo test --workspace` | أخضر، ويتضمن اختبار P3.2 |
| جودة Rust | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف |
| تنسيق Rust | `cargo fmt --all -- --check` | نظيف |

المخرجات المضافة:

- هجرة `0013_orders_ops` للحالات `voided/refunded/completed` وأسباب الإبطال والاسترداد وتاريخ الإكمال.
- مسارات `/api/v1/orders/{id}/split|void|refund|reprint|complete`.
- تقسيم مسودة إلى طلب فرعي بتحديث كميات الأسطر وإعادة احتساب الإجماليات.
- الاسترداد يعكس القيود الدفترية ويطبع حالته مع audit داخل المعاملة.
- الإعادة للطباعة تسجل عملية تدقيق؛ الإكمال مقيد بطلب مدفوع فقط.
