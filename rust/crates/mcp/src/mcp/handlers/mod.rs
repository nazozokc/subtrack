use super::response::Resp;
use super::schema::validate_tool_call;

mod analytics;
mod bulk;
mod expenses;
mod metadata;
mod subscriptions;
mod summary;

use analytics::*;
use bulk::*;
use expenses::*;
use metadata::*;
use subscriptions::*;
use summary::*;

pub(super) fn call_tool(
    name: &str,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Resp {
    if let Some(err) = validate_tool_call(name, args) {
        return Resp::err(err);
    }
    match name {
        "list_subscriptions" => handle_list_subscriptions(args),
        "get_subscription" => handle_get_subscription(args),
        "search_subscriptions" => handle_search_subscriptions(args),
        "add_subscription" => handle_add_subscription(args),
        "delete_subscription" => handle_delete_subscription(args),
        "get_summary" => handle_get_summary(args),
        "get_upcoming" => handle_get_upcoming(args),
        "get_calendar" => handle_get_calendar(args),
        "export_data" => handle_export_data(args),
        "edit_subscription" => handle_edit_subscription(args),
        "get_history" => handle_get_history(args),
        "get_analytics" => handle_get_analytics(args),
        "get_forecast" => handle_get_forecast(args),
        "compare" => handle_compare(args),
        "bulk_operations" => handle_bulk_operations(args),
        "get_trials" => handle_get_trials(args),
        "list_tags" => handle_list_tags(args),
        "get_tag_subscriptions" => handle_get_tag_subscriptions(args),
        "get_usage_total" => handle_get_usage_total(args),
        "list_usage" => handle_list_usage(args),
        "list_expenses" => handle_list_expenses(args),
        "get_expense_totals" => handle_get_expense_totals(args),
        "add_expense" => handle_add_expense(args),
        "delete_expense" => handle_delete_expense(args),
        "get_audit_logs" => handle_get_audit_logs(args),
        _ => Resp::err(format!("Unknown tool: {}", name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static DB_ENV: Mutex<()> = Mutex::new(());

    fn obj(value: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
        value.as_object().unwrap().clone()
    }

    fn text(resp: &Resp) -> serde_json::Value {
        let envelope: serde_json::Value = serde_json::from_str(&resp.to_json()).unwrap();
        assert!(envelope.get("isError").is_none(), "{}", envelope);
        serde_json::from_str(envelope["content"][0]["text"].as_str().unwrap()).unwrap()
    }

    #[test]
    fn expense_tools_round_trip_through_a_temporary_db() {
        let _guard = DB_ENV.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("subtrack-mcp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let previous = std::env::var("SUBSC_CLI_DB_DIR").ok();
        unsafe { std::env::set_var("SUBSC_CLI_DB_DIR", &dir) };

        let added = call_tool(
            "add_expense",
            Some(&obj(serde_json::json!({
                "date": "2026-11-23",
                "items": [
                    { "amount": 10, "currency": "jpy", "category": "Food" },
                    { "amount": 5, "currency": "JPY", "category": "transport" }
                ]
            }))),
        );
        assert_eq!(text(&added)["success"], true);

        let listed = text(&call_tool(
            "list_expenses",
            Some(&obj(serde_json::json!({ "date": "2026-11-23" }))),
        ));
        assert_eq!(listed[0]["items"].as_array().unwrap().len(), 2);
        assert_eq!(listed[0]["totals"][0]["amount"], 15.0);

        let totals = text(&call_tool(
            "get_expense_totals",
            Some(&obj(serde_json::json!({
                "from": "2026-11-01",
                "to": "2026-11-30",
                "group": "category"
            }))),
        ));
        assert_eq!(totals["groups"][0]["key"], "food");
        assert_eq!(totals["totals"][0]["amount"], 15.0);

        let unconfirmed = call_tool(
            "delete_expense",
            Some(&obj(
                serde_json::json!({ "selector": "2026-11-23", "itemId": 1 }),
            )),
        );
        assert!(unconfirmed.to_json().contains("\"isError\":true"));

        let deleted_item = call_tool(
            "delete_expense",
            Some(&obj(serde_json::json!({
                "selector": "2026-11-23", "itemId": 1, "confirm": true
            }))),
        );
        assert_eq!(text(&deleted_item)["success"], true);

        let deleted_day = call_tool(
            "delete_expense",
            Some(&obj(serde_json::json!({
                "selector": "2026-11-23", "confirm": true
            }))),
        );
        assert_eq!(text(&deleted_day)["success"], true);

        match previous {
            Some(value) => unsafe { std::env::set_var("SUBSC_CLI_DB_DIR", value) },
            None => unsafe { std::env::remove_var("SUBSC_CLI_DB_DIR") },
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
