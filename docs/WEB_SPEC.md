# Spec: الواجهة الموازية الكاملة — V1

## Objective

بناء نسخة موازية **كاملة** من واجهة Restaurant OS (React + Electron) تتحدث مع خادم Rust، دون تعديل أي ملف في نسخة TypeScript الحالية (`apps/`، `packages/`).

الشاشات المطلوبة (كما في `apps/web/src/app/router.tsx`): `/setup`، `/login`، `/pos`، `/waiter`، `/admin/*` (catalog + items + modifiers + combos + users + settings + reports + audit)، `/kds/:deviceId`، `/board`، مع الورديات والدرج والطباعة والصالة.

المستخدمون: مالك/مدير، كاشير، نادل، مطبخ. النجاح = تشغيل كل التدفقات الحالية على خادم Rust مع اختبارات E2E تغطي المسار الكامل، وصفر تعديل على نسخة TypeScript.

## Capability Map

| Module id | المسؤولية | يعتمد على |
|---|---|---|
| `identity` | setup، login/logout، users، roles، 44 صلاحية، جلسات | — |
| `catalog` | فئات، أصناف، إضافات، كومبوهات، محطات، ضريبة، قائمة، رفع صور | identity |
| `ordering` | سلة، quote، place، split/void/refund/reprint/complete، دفع | catalog, identity |
| `kitchen` | أجهزة KDS، طابور، تحديث أسطر، bump/recall، لوحة النداء | ordering |
| `settings` | إعدادات فرع، طرق دفع، طابعات، شاشات KDS | identity |
| `shifts` | وردية حالية، فتح/إغلاق/إغلاق قسري، حركات نقد، درج، تقرير X، print-x | settings, ordering |
| `floor` | مناطق/طاولات، فتح/إغلاق طاولة | ordering |
| `.reporting` | تقارير sales/vat/adjustments/tenders/branches + audit + تصدير | ordering, shifts |
| `realtime` | 9 أحداث و4 غرف (بديل Socket.IO) | كل ما سبق |
| `printing` | print-jobs، اختبار طابعة، قوالب إيصال/تقرير | settings, shifts |
| `desktop` | غلاف Electron يشغّل `ros-server` | كل ما سبق |

**ترتيب البناء:** identity → catalog → ordering → kitchen → settings → shifts → floor → reporting → realtime → printing → desktop.

## Tech Stack

- **Frontend:** React 19 + TypeScript + Vite 8 + TanStack Query v5 + react-router v8 + Tailwind 4 + Zod + i18n (ar/fr).
- **إعادة استخدام للقراءة فقط:** `@ros/ui` (Button/Dialog/Input + tokens.css + خط IBM Plex Sans Arabic)، `@ros/shared/permissions` (44 مفتاحاً) — بدون تعديلها.
- **Backend:** Actix-web + Diesel + PostgreSQL الموجود في `rust/`، موسَّع بمسارات ومخططات جديدة.
- **اللحظي:** SSE عبر Actix (`EventSource` في الواجهة) بدل Socket.IO؛ الأحداث تنبيه فقط ثم إعادة قراءة من REST (نفس قرار TS A5).
- **سطح API:** بادئة `/api/v1` مضافة إلى Rust كـ scope، مع الإبقاء على المسارات الحالية بلا بادئة لتوافق اختبارات M1.
- **Desktop:** Electron (JS كما الأصل) يشغّل ثنائي `ros-server` بدل `apps/api/dist/main.js`.
- **الاختبارات:** Vitest + happy-dom (وحدات/مكوّنات)، Playwright (E2E)، اختبارات Rust للتكامل.

## Commands

```bash
# الخادم
docker compose -f rust/docker-compose.yml up -d postgres
export DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros
cargo test --manifest-path rust/Cargo.toml --workspace
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo run --manifest-path rust/Cargo.toml -p ros-server

# الواجهة الموازية
npm --prefix rust/web install
npm --prefix rust/web run dev       # Vite على 5174، proxy /api → 3001
npm --prefix rust/web test          # Vitest
npm --prefix rust/web run build     # إخراج rust/web/dist
npm --prefix rust/web run e2e       # Playwright

# الدخان الكامل
./rust/scripts/smoke.sh             # M1 (قائم)
./rust/scripts/smoke-full.sh        # جديد: يشغّل Rust + web + E2E
```

## Project Structure

```
rust/
├── web/                         # تطبيق React موازٍ (جديد)
│   ├── package.json, vite.config.ts, tsconfig.json, index.html
│   ├── src/
│   │   ├── app/                 # api-client, provider, router, i18n, sse
│   │   ├── features/            # session, catalog, orders, kds, settings,
│   │   │                        # users, shifts, floor, reports, printing
│   │   └── surfaces/            # setup, login, pos, waiter, admin/*, kds, board
│   └── e2e/                     # Playwright specs
├── desktop/                     # غلاف Electron موازٍ (جديد)
│   ├── src/main.js, src/preload.cjs, package.json
├── crates/
│   ├── db/src/repositories/     # مُوسَّع: users, catalog, ordering, kitchen,
│   │                            # settings, shifts, floor, reporting, printing
│   ├── db/migrations/           # 0007+ للجداول الجديدة
│   └── api/src/                 # موسَّع: modules + guards + SSE
└── docs/WEB_SPEC.md, WEB_TODO.md, VERIFICATION.md
```

## Code Style

عميل API موحّد snake_case مع تحقق Zod، بلا بادئة في تعريف المسار (تُضاف في `fetchJson`):

```ts
// rust/web/src/app/api-client.ts
export async function api<T>(
  path: string,
  schema: z.ZodType<T>,
  init?: RequestInit,
): Promise<T> {
  const res = await fetch(`/api/v1${path}`, {
    credentials: 'same-origin',
    ...init,
    headers: { 'Content-Type': 'application/json', ...init?.headers },
  });
  const json = await res.json();
  if (!res.ok) throw new ApiError(res.status, json.error);
  return schema.parse(json);
}
```

قواعد: `snake_case` في الرسائل，`camelCase` في TypeScript، تحويل صريح في طبقة features؛ المبالغ `*_minor_cents` أعداد صحيحة (`i64`)، النسب `*_bps` من 0 إلى 10000؛ كل استعلام مقيد بـ `tenant_id` + `branch_id`؛ كل عملية كتابة تسجل audit في نفس المعاملة.

## Testing Strategy

- **Rust:** اختبار تكامل لكل مسار جديد (RED أولاً) على قاعدة معزولة (`TestDb`)، مع التحقق من الصلاحية وعزل tenant/branch و atomicity الـ audit.
- **Vitest:** اختبارات api-client و features وكل شاشة (`*.test.tsx`) بنسخة happy-dom.
- **Playwright:** E2E على خادم Rust حقيقي + `vite preview`، يغطي: setup → login → catalog → order → kitchen → pay، ثم POS/waiter/KDS/board/admin/shifts/reports.
- **الدخان:** `smoke-full.sh` يفشل عند أي انحراف في الحالة أو الجسم.

## Boundaries

- **Always:** عدم لمس `apps/` أو `packages/`؛ RED قبل GREEN؛ عزل tenant/branch؛ audit داخل المعاملة؛ عملة MAD بالسنتيم؛ رفض افتراضي للصلاحيات.
- **Ask first:** تغيير شكل عقد Rust الحالي (مثلاً إضافة بادئة `/api/v1` بشكل دائم)؛ إضافة تبعيات Rust جديدة؛ ربط Electron بعتاد/رخصة/تحديث؛ أي توسّع سحابي متعدد الفروع.
- **Never:** `git commit` بلا إذن؛ فاصلة عائمة للمبالغ؛ تجاوز حارس الصلاحيات؛ حذف أو تعديل ملفات TS الحالية.

## Success Criteria

1. كل مسارات الجدول 9 في Capability Map متاحة على `/api/v1` وتخضع لـ RBAC.
2. كل شاشات `router.tsx` الحالية تعمل في `rust/web` مقابل خادم Rust.
3. استبدال Socket.IO بـ SSE دون فقدان تحديثات KDS/board/print/shift.
4. `cargo test --workspace` + `clippy -D warnings` + `fmt --check` + Vitest + Playwright + `smoke-full.sh` كلها خضراء.
5. فرق Git يُظهر additions تحت `rust/` فقط، وصفر تعديل تحت `apps/` أو `packages/`.

## Out of Scope (Deferred)

- المزامنة السحابية/لوحة الفروع المتعددة (`/reports/branches`، cloud mode).
- طباعة USB الفعلية (`packages/escpos` قناة `usb` تنتظر العتاد) — تبقى `tcp|dummy`.
- قنوات Electron المعطلة أصلاً (`set-kiosk`، `import-license`، `install-update`).
- وحدات inventory/purchases/accounting/employees/attendance/delivery (مخططاتها موجودة لكن لا شاشات في Router).

## Decisions (Resolved)

1. **بادئة API:** scope مزدوج — `/api/v1/*` هو الواجهة الرسمية، مع الإبقاء على المسارات الحالية بلا بادئة لتوافق اختبارات M1.
2. **اللحظي:** SSE عبر Actix؛ الأحداث تنبيه فقط ثم إعادة قراءة REST. Socket.IO مستبعد.
3. **إعادة استخدام الحزم:** `rust/web` يستورد `@ros/ui` و`@ros/shared/permissions` للقراءة فقط من monorepo؛ مخططات Zod الجديدة خاصة بـ Rust تعيش في `rust/web/src/features/*/schemas.ts`.
4. **اللغات:** ar/fr كما الأصل.
5. **Electron:** غلاف `rust/desktop` في المرحلة الأخيرة بعد اكتمال الواجهة واختبارات E2E.
6. **النطاق الكامل:** يشمل كل شاشات Router الحالية؛ يستبعد صراحةً وحدات Out of Scope (cloud sync/branches board, USB فعلي، قنوات Electron المعطلة أصلاً، وحدات inventory/purchases/accounting/employees/attendance/delivery بلا شاشات).
