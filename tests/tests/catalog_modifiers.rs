//! P2.2 — Modifiers and combos: modifier-groups/options CRUD, item linking,
//! combos with item lines. All on `/api/v1`; reads need `catalog.read`,
//! writes need `catalog.write`.

mod common;

use actix_web::{http::StatusCode, test};
use common::{TestDb, TestService, app_for, bootstrap};
use serde_json::{Value, json};

async fn post(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
    body: Value,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::post()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .set_json(&body)
            .to_request(),
    )
    .await
}

async fn patch(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
    body: Value,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::patch()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .set_json(&body)
            .to_request(),
    )
    .await
}

async fn delete(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::delete()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .to_request(),
    )
    .await
}

async fn get(app: &impl TestService, uri: &str, cookie: &str) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::get()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .to_request(),
    )
    .await
}

async fn put(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
    body: Value,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::put()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .set_json(&body)
            .to_request(),
    )
    .await
}

async fn login_cashier(app: &impl TestService, owner_cookie: &str) -> String {
    let created = post(
        app,
        "/api/v1/users",
        owner_cookie,
        json!({ "displayName": "Cashier Mod", "pin": "1357", "roleKeys": ["cashier"] }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED, "create cashier");
    let login = post(app, "/api/v1/auth/pin", "", json!({ "pin": "1357" })).await;
    assert_eq!(login.status(), StatusCode::OK, "cashier login");
    login
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .expect("cashier cookie")
        .to_owned()
}

async fn create_item(app: &impl TestService, cookie: &str, name: &str, price_cents: i64) -> String {
    let created = post(
        app,
        "/api/v1/catalog/items",
        cookie,
        json!({ "name": name, "price_cents": price_cents }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED, "create item");
    let body: Value = test::read_body_json(created).await;
    body["id"].as_str().unwrap().to_owned()
}

#[actix_web::test]
async fn modifier_group_and_options_lifecycle() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    // CREATE group with bilingual names, selection bounds and position.
    let created = post(
        &app,
        "/api/v1/catalog/modifier-groups",
        &cookie,
        json!({
            "name": "إضافات",
            "name_ar": "إضافات",
            "name_fr": "Suppléments",
            "min_select": 1,
            "max_select": 3,
            "position": 2
        }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED, "create group");
    let group: Value = test::read_body_json(created).await;
    let group_id = group["id"].as_str().unwrap().to_owned();
    assert_eq!(group["min_select"], 1);
    assert_eq!(group["max_select"], 3);
    // `required` is derived from min_select >= 1.
    assert_eq!(group["required"], true);
    assert_eq!(group["archived"], false);
    assert_eq!(group["options"], json!([]));

    // READ single.
    let single = get(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}"),
        &cookie,
    )
    .await;
    assert_eq!(single.status(), StatusCode::OK, "get group");

    // CREATE options — snake_case and camelCase inputs both accepted.
    let opt1 = post(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}/options"),
        &cookie,
        json!({
            "name": "جبن إضافي",
            "name_fr": "Fromage supplémentaire",
            "price_delta_cents": 200,
            "position": 1
        }),
    )
    .await;
    assert_eq!(opt1.status(), StatusCode::CREATED, "create option 1");
    let opt1_body: Value = test::read_body_json(opt1).await;
    let opt1_id = opt1_body["id"].as_str().unwrap().to_owned();
    assert_eq!(opt1_body["price_delta_cents"], 200);
    assert_eq!(opt1_body["available"], true);

    let opt2 = post(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}/options"),
        &cookie,
        json!({ "name": "صوص حار", "priceDeltaCents": 150 }),
    )
    .await;
    assert_eq!(opt2.status(), StatusCode::CREATED, "create option 2");
    let opt2_body: Value = test::read_body_json(opt2).await;
    let opt2_id = opt2_body["id"].as_str().unwrap().to_owned();
    assert_eq!(opt2_body["price_delta_cents"], 150);

    // GET single group nests both options.
    let single: Value = test::read_body_json(
        get(
            &app,
            &format!("/api/v1/catalog/modifier-groups/{group_id}"),
            &cookie,
        )
        .await,
    )
    .await;
    let options = single["options"].as_array().expect("options array");
    assert_eq!(options.len(), 2, "both options nested");
    assert_eq!(options[0]["id"], *opt2_id, "position 0 sorts first");
    assert_eq!(options[1]["id"], *opt1_id);

    // UPDATE group — bounds become optional (min 0, unlimited).
    let relaxed = patch(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}"),
        &cookie,
        json!({ "min_select": 0, "max_select": null, "name_fr": "Suppléments du chef" }),
    )
    .await;
    assert_eq!(relaxed.status(), StatusCode::OK, "relax bounds");
    let relaxed_body: Value = test::read_body_json(relaxed).await;
    assert_eq!(relaxed_body["min_select"], 0);
    assert!(relaxed_body["max_select"].is_null(), "max cleared");
    assert_eq!(relaxed_body["required"], false);
    assert_eq!(relaxed_body["name_fr"], "Suppléments du chef");

    // Inconsistent bounds are rejected.
    let crossed = patch(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}"),
        &cookie,
        json!({ "min_select": 5, "max_select": 2 }),
    )
    .await;
    assert_eq!(crossed.status(), StatusCode::BAD_REQUEST, "max < min");

    let zero_max = post(
        &app,
        "/api/v1/catalog/modifier-groups",
        &cookie,
        json!({ "name": "Bad", "max_select": 0 }),
    )
    .await;
    assert_eq!(zero_max.status(), StatusCode::BAD_REQUEST, "max 0");

    let negative_min = post(
        &app,
        "/api/v1/catalog/modifier-groups",
        &cookie,
        json!({ "name": "Bad", "min_select": -1 }),
    )
    .await;
    assert_eq!(negative_min.status(), StatusCode::BAD_REQUEST, "min < 0");

    // UPDATE option — availability toggle; negative delta rejected.
    let hidden = patch(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}/options/{opt1_id}"),
        &cookie,
        json!({ "available": false }),
    )
    .await;
    assert_eq!(hidden.status(), StatusCode::OK, "toggle option");
    let hidden_body: Value = test::read_body_json(hidden).await;
    assert_eq!(hidden_body["available"], false);

    let negative_delta = patch(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}/options/{opt1_id}"),
        &cookie,
        json!({ "price_delta_cents": -1 }),
    )
    .await;
    assert_eq!(
        negative_delta.status(),
        StatusCode::BAD_REQUEST,
        "negative delta"
    );

    // Option into an unknown group → 404.
    let orphan = post(
        &app,
        "/api/v1/catalog/modifier-groups/00000000-0000-0000-0000-000000000009/options",
        &cookie,
        json!({ "name": "X" }),
    )
    .await;
    assert_eq!(orphan.status(), StatusCode::NOT_FOUND, "orphan option");

    // ARCHIVE option via DELETE — marked archived in the group payload.
    let archived_opt = delete(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}/options/{opt2_id}"),
        &cookie,
    )
    .await;
    assert_eq!(archived_opt.status(), StatusCode::OK, "archive option");
    let after: Value = test::read_body_json(
        get(
            &app,
            &format!("/api/v1/catalog/modifier-groups/{group_id}"),
            &cookie,
        )
        .await,
    )
    .await;
    let options = after["options"].as_array().expect("options array");
    assert_eq!(options.len(), 2, "archived option stays visible, flagged");
    assert!(
        options
            .iter()
            .any(|o| o["id"] == *opt2_id && o["archived"] == true),
        "archived option flagged"
    );

    // ARCHIVE group — hidden from default list, visible with include_archived.
    let archived_group = delete(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}"),
        &cookie,
    )
    .await;
    assert_eq!(archived_group.status(), StatusCode::OK, "archive group");
    let list: Value =
        test::read_body_json(get(&app, "/api/v1/catalog/modifier-groups", &cookie).await).await;
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .all(|g| g["id"] != *group_id),
        "archived group hidden by default"
    );
    let all: Value = test::read_body_json(
        get(
            &app,
            "/api/v1/catalog/modifier-groups?include_archived=true",
            &cookie,
        )
        .await,
    )
    .await;
    assert!(
        all.as_array()
            .unwrap()
            .iter()
            .any(|g| g["id"] == *group_id && g["archived"] == true),
        "include_archived shows it"
    );
}

#[actix_web::test]
async fn item_modifier_group_linking_replaces_set() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let item_id = create_item(&app, &cookie, "Pizza", 8000).await;
    let mut group_ids = Vec::new();
    for name in ["حجم", "إضافات", "صلصات"] {
        let created = post(
            &app,
            "/api/v1/catalog/modifier-groups",
            &cookie,
            json!({ "name": name }),
        )
        .await;
        assert_eq!(created.status(), StatusCode::CREATED, "create group");
        let group: Value = test::read_body_json(created).await;
        group_ids.push(group["id"].as_str().unwrap().to_owned());
    }

    // LINK two groups — array order defines the sort position.
    let linked = put(
        &app,
        &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
        &cookie,
        json!({ "group_ids": [group_ids[1], group_ids[0]] }),
    )
    .await;
    assert_eq!(linked.status(), StatusCode::OK, "link groups");
    let linked_body: Value = test::read_body_json(linked).await;
    let linked_list = linked_body.as_array().expect("array of groups");
    assert_eq!(linked_list.len(), 2);
    assert_eq!(linked_list[0]["id"], group_ids[1], "array order wins");
    assert_eq!(linked_list[1]["id"], group_ids[0]);

    // READ the same view back.
    let read: Value = test::read_body_json(
        get(
            &app,
            &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
            &cookie,
        )
        .await,
    )
    .await;
    assert_eq!(read.as_array().unwrap().len(), 2, "read back links");

    // RE-LINK with a single group — the set is replaced, not appended.
    let relinked = put(
        &app,
        &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
        &cookie,
        json!({ "groupIds": [group_ids[2]] }),
    )
    .await;
    assert_eq!(relinked.status(), StatusCode::OK, "relink");
    let relinked_body: Value = test::read_body_json(relinked).await;
    let relinked_list = relinked_body.as_array().expect("array");
    assert_eq!(relinked_list.len(), 1, "set replaced");
    assert_eq!(relinked_list[0]["id"], group_ids[2]);

    // Unknown group → 404.
    let unknown = put(
        &app,
        &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
        &cookie,
        json!({ "group_ids": ["00000000-0000-0000-0000-000000000007"] }),
    )
    .await;
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND, "unknown group");

    // Duplicate group ids → 400.
    let duplicate = put(
        &app,
        &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
        &cookie,
        json!({ "group_ids": [group_ids[0], group_ids[0]] }),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST, "duplicate");
}

#[actix_web::test]
async fn combo_lifecycle_and_validation() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let item1 = create_item(&app, &cookie, "برجر", 6000).await;
    let item2 = create_item(&app, &cookie, "بطاطس", 2500).await;

    // CREATE combo with two lines (camelCase input).
    let created = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({
            "name": "وجبة الغداء",
            "nameFr": "Menu déjeuner",
            "priceCents": 7500,
            "taxRateBps": 1000,
            "items": [
                { "itemId": item1, "quantity": 1 },
                { "itemId": item2 }
            ]
        }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED, "create combo");
    let combo: Value = test::read_body_json(created).await;
    let combo_id = combo["id"].as_str().unwrap().to_owned();
    assert_eq!(combo["price_cents"], 7500);
    assert_eq!(combo["tax_rate_bps"], 1000);
    assert_eq!(combo["available"], true);
    let lines = combo["items"].as_array().expect("combo items");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["item_id"], *item1);
    assert_eq!(lines[0]["quantity"], 1);
    assert_eq!(lines[0]["name"], "برجر", "item name joined");
    assert_eq!(lines[1]["quantity"], 1, "quantity defaults to 1");

    // READ single and list.
    let single: Value = test::read_body_json(
        get(&app, &format!("/api/v1/catalog/combos/{combo_id}"), &cookie).await,
    )
    .await;
    assert_eq!(single["items"].as_array().unwrap().len(), 2);
    let list: Value =
        test::read_body_json(get(&app, "/api/v1/catalog/combos", &cookie).await).await;
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == *combo_id)
    );

    // UPDATE price/name and replace the item set.
    let updated = patch(
        &app,
        &format!("/api/v1/catalog/combos/{combo_id}"),
        &cookie,
        json!({
            "price_cents": 8200,
            "name_fr": "Menu déjeuner complet",
            "items": [{ "item_id": item1, "quantity": 2 }]
        }),
    )
    .await;
    assert_eq!(updated.status(), StatusCode::OK, "patch combo");
    let updated_body: Value = test::read_body_json(updated).await;
    assert_eq!(updated_body["price_cents"], 8200);
    assert_eq!(updated_body["name_fr"], "Menu déjeuner complet");
    let lines = updated_body["items"].as_array().expect("replaced items");
    assert_eq!(lines.len(), 1, "item set replaced");
    assert_eq!(lines[0]["quantity"], 2);

    // VALIDATION.
    let unknown_item = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({
            "name": "Bad",
            "price_cents": 100,
            "items": [{ "item_id": "00000000-0000-0000-0000-000000000005" }]
        }),
    )
    .await;
    assert_eq!(unknown_item.status(), StatusCode::NOT_FOUND, "unknown item");

    let duplicate = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({
            "name": "Bad",
            "price_cents": 100,
            "items": [
                { "item_id": item1 },
                { "item_id": item1 }
            ]
        }),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST, "dup item");

    let empty = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({ "name": "Bad", "price_cents": 100, "items": [] }),
    )
    .await;
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST, "empty items");

    let negative = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({ "name": "Bad", "price_cents": -5, "items": [{ "item_id": item1 }] }),
    )
    .await;
    assert_eq!(negative.status(), StatusCode::BAD_REQUEST, "negative price");

    let tax_high = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({ "name": "Bad", "price_cents": 100, "taxRateBps": 10001, "items": [{ "item_id": item1 }] }),
    )
    .await;
    assert_eq!(tax_high.status(), StatusCode::BAD_REQUEST, "tax > 10000");

    let zero_qty = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({
            "name": "Bad",
            "price_cents": 100,
            "items": [{ "item_id": item1, "quantity": 0 }]
        }),
    )
    .await;
    assert_eq!(zero_qty.status(), StatusCode::BAD_REQUEST, "quantity 0");

    // ARCHIVE via DELETE — hidden from list, single read still works.
    let archived = delete(&app, &format!("/api/v1/catalog/combos/{combo_id}"), &cookie).await;
    assert_eq!(archived.status(), StatusCode::OK, "archive combo");
    let list: Value =
        test::read_body_json(get(&app, "/api/v1/catalog/combos", &cookie).await).await;
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .all(|c| c["id"] != *combo_id),
        "archived combo hidden"
    );
    let single = get(&app, &format!("/api/v1/catalog/combos/{combo_id}"), &cookie).await;
    assert_eq!(single.status(), StatusCode::OK, "archived combo readable");
    let single_body: Value = test::read_body_json(single).await;
    assert_eq!(single_body["archived"], true);
}

#[actix_web::test]
async fn cashier_reads_modifiers_and_combos_but_cannot_write() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;
    let cashier = login_cashier(&app, &cookie).await;

    let item_id = create_item(&app, &cookie, "Falafel", 3000).await;
    let group = post(
        &app,
        "/api/v1/catalog/modifier-groups",
        &cookie,
        json!({ "name": "صوصات" }),
    )
    .await;
    let group: Value = test::read_body_json(group).await;
    let group_id = group["id"].as_str().unwrap().to_owned();
    let combo = post(
        &app,
        "/api/v1/catalog/combos",
        &cookie,
        json!({ "name": "كومبو", "price_cents": 5000, "items": [{ "item_id": item_id }] }),
    )
    .await;
    assert_eq!(combo.status(), StatusCode::CREATED, "owner combo");
    let combo: Value = test::read_body_json(combo).await;
    let combo_id = combo["id"].as_str().unwrap().to_owned();

    // Reads allowed.
    for uri in [
        "/api/v1/catalog/modifier-groups",
        &format!("/api/v1/catalog/modifier-groups/{group_id}"),
        "/api/v1/catalog/combos",
        &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
    ] {
        let read = get(&app, uri, &cashier).await;
        assert_eq!(read.status(), StatusCode::OK, "cashier reads {uri}");
    }

    // Writes forbidden.
    let create_group = post(
        &app,
        "/api/v1/catalog/modifier-groups",
        &cashier,
        json!({ "name": "Hack" }),
    )
    .await;
    assert_eq!(create_group.status(), StatusCode::FORBIDDEN, "create group");

    let create_option = post(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}/options"),
        &cashier,
        json!({ "name": "Hack" }),
    )
    .await;
    assert_eq!(
        create_option.status(),
        StatusCode::FORBIDDEN,
        "create option"
    );

    let link = put(
        &app,
        &format!("/api/v1/catalog/items/{item_id}/modifier-groups"),
        &cashier,
        json!({ "group_ids": [group_id] }),
    )
    .await;
    assert_eq!(link.status(), StatusCode::FORBIDDEN, "link groups");

    let create_combo = post(
        &app,
        "/api/v1/catalog/combos",
        &cashier,
        json!({ "name": "Hack", "price_cents": 1, "items": [{ "item_id": item_id }] }),
    )
    .await;
    assert_eq!(create_combo.status(), StatusCode::FORBIDDEN, "create combo");

    let patch_combo = patch(
        &app,
        &format!("/api/v1/catalog/combos/{combo_id}"),
        &cashier,
        json!({ "price_cents": 1 }),
    )
    .await;
    assert_eq!(patch_combo.status(), StatusCode::FORBIDDEN, "patch combo");

    let archive_group = delete(
        &app,
        &format!("/api/v1/catalog/modifier-groups/{group_id}"),
        &cashier,
    )
    .await;
    assert_eq!(
        archive_group.status(),
        StatusCode::FORBIDDEN,
        "archive group"
    );
}
