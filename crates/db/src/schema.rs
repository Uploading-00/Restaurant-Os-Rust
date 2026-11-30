//! Diesel table definitions. This is the single source of truth for SQL column names.

diesel::table! {
    restaurants (id) {
        id -> Uuid,
        name -> Text,
        currency -> Text,
        tax_rate_bps -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    branches (id) {
        id -> Uuid,
        restaurant_id -> Uuid,
        name -> Text,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        restaurant_id -> Uuid,
        branch_id -> Uuid,
        display_name -> Text,
        pin_hash -> Text,
        role -> Text,
        failed_attempts -> Int4,
        locked_until -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        email -> Nullable<Text>,
        password_hash -> Nullable<Text>,
        is_active -> Bool,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    role_permissions (role, permission) {
        role -> Text,
        permission -> Text,
    }
}

diesel::table! {
    sessions (token) {
        token -> Text,
        user_id -> Uuid,
        restaurant_id -> Uuid,
        branch_id -> Uuid,
        created_at -> Timestamptz,
        expires_at -> Timestamptz,
    }
}

diesel::table! {
    audit_log (id) {
        id -> Int8,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        actor_id -> Nullable<Uuid>,
        action -> Text,
        entity_type -> Text,
        entity_id -> Text,
        metadata -> Jsonb,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    categories (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        name -> Text,
        name_ar -> Nullable<Text>,
        name_fr -> Nullable<Text>,
        position -> Int4,
        archived -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    stations (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        name -> Text,
        name_ar -> Nullable<Text>,
        name_fr -> Nullable<Text>,
        archived -> Bool,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    items (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        category_id -> Nullable<Uuid>,
        name -> Text,
        name_ar -> Nullable<Text>,
        name_fr -> Nullable<Text>,
        price_cents -> Int8,
        active -> Bool,
        available -> Bool,
        archived -> Bool,
        tax_rate_bps -> Int4,
        station_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    orders (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        status -> Text,
        subtotal_cents -> Int8,
        tax_cents -> Int8,
        total_cents -> Int8,
        tax_rate_bps -> Int4,
        created_by -> Uuid,
        created_at -> Timestamptz,
        paid_at -> Nullable<Timestamptz>,
        idempotency_key -> Nullable<Text>,
        void_reason -> Nullable<Text>,
        refund_reason -> Nullable<Text>,
        completed_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    order_items (id) {
        id -> Uuid,
        order_id -> Uuid,
        item_id -> Uuid,
        name_snapshot -> Text,
        unit_price_cents -> Int8,
        quantity -> Int4,
        line_total_cents -> Int8,
    }
}

diesel::table! {
    modifier_groups (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        name -> Text,
        name_ar -> Nullable<Text>,
        name_fr -> Nullable<Text>,
        min_select -> Int4,
        max_select -> Nullable<Int4>,
        position -> Int4,
        archived -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    modifier_options (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        group_id -> Uuid,
        name -> Text,
        name_ar -> Nullable<Text>,
        name_fr -> Nullable<Text>,
        price_delta_cents -> Int8,
        position -> Int4,
        available -> Bool,
        archived -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    item_modifier_groups (item_id, group_id) {
        item_id -> Uuid,
        group_id -> Uuid,
        position -> Int4,
    }
}

diesel::table! {
    combos (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        name -> Text,
        name_ar -> Nullable<Text>,
        name_fr -> Nullable<Text>,
        price_cents -> Int8,
        tax_rate_bps -> Int4,
        available -> Bool,
        archived -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    combo_items (combo_id, item_id) {
        combo_id -> Uuid,
        item_id -> Uuid,
        quantity -> Int4,
        position -> Int4,
    }
}

diesel::table! {
    kitchen_queue (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        order_id -> Uuid,
        station -> Text,
        status -> Text,
        created_at -> Timestamptz,
        fired_at -> Nullable<Timestamptz>,
        completed_at -> Nullable<Timestamptz>,
        line_id -> Nullable<Uuid>,
        name_snapshot -> Nullable<Text>,
        quantity -> Nullable<Int4>,
        ready_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    kds_devices (id) {
        id -> Uuid,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        name -> Text,
        stations -> Array<Text>,
        fullscreen -> Bool,
        sound_enabled -> Bool,
        last_seen_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    user_roles (user_id, role_key) {
        user_id -> Uuid,
        role_key -> Text,
    }
}

diesel::table! {
    ledger_entries (id) {
        id -> Int8,
        tenant_id -> Uuid,
        branch_id -> Uuid,
        order_id -> Uuid,
        account -> Text,
        direction -> Text,
        amount_cents -> Int8,
        created_at -> Timestamptz,
    }
}

diesel::joinable!(modifier_options -> modifier_groups (group_id));
diesel::joinable!(item_modifier_groups -> items (item_id));
diesel::joinable!(item_modifier_groups -> modifier_groups (group_id));
diesel::joinable!(combo_items -> combos (combo_id));
diesel::joinable!(combo_items -> items (item_id));

diesel::allow_tables_to_appear_in_same_query!(
    restaurants,
    branches,
    users,
    user_roles,
    role_permissions,
    sessions,
    audit_log,
    categories,
    stations,
    items,
    modifier_groups,
    modifier_options,
    item_modifier_groups,
    combos,
    combo_items,
    orders,
    order_items,
    kitchen_queue,
    kds_devices,
    ledger_entries,
);
