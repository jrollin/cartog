//! A misspelled or unsupported argument must fail, never be silently dropped.

use super::test_provider;
use crate::*;
use rmcp::model::CallToolRequestParams;
use rmcp::ServiceExt;

fn server() -> CartogServer {
    CartogServer::new_degraded_for_tests(
        test_provider(),
        indexer::RedactionConfig::disabled(),
        indexer::WalkFilter::unrestricted(),
    )
    .expect("server constructs")
    .with_federated(Federation::Full)
}

#[tokio::test]
async fn every_tool_declares_and_enforces_a_closed_argument_set() {
    let (server_t, client_t) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        if let Ok(running) = server().serve(server_t).await {
            let _ = running.waiting().await;
        }
    });
    let client = ().serve(client_t).await.expect("client connects");
    let tools = client.list_tools(None).await.expect("tools/list").tools;
    assert_eq!(tools.len(), 18);

    for tool in tools {
        let name = tool.name.to_string();
        assert_eq!(
            tool.input_schema.get("additionalProperties"),
            Some(&serde_json::Value::Bool(false)),
            "{name} schema must be closed"
        );

        // Satisfy the required fields so only the extra one can be at fault.
        let mut args: serde_json::Map<String, serde_json::Value> = tool
            .input_schema
            .get("required")
            .and_then(|r| r.as_array())
            .into_iter()
            .flatten()
            .filter_map(|f| Some((f.as_str()?.to_string(), "x".into())))
            .collect();
        args.insert("db".into(), "/other/db.sqlite".into());

        let outcome = client
            .call_tool(CallToolRequestParams::new(name.clone()).with_arguments(args))
            .await;
        let text = match outcome {
            Ok(r) => {
                assert_eq!(r.is_error, Some(true), "{name} accepted `db`");
                format!("{:?}", r.content)
            }
            Err(e) => e.to_string(),
        };
        assert!(
            text.contains("unknown field `db`"),
            "{name} must name the bad field: {text}"
        );
    }
}

/// Some clients add `_meta`, or a placeholder for a tool that takes no parameters.
#[tokio::test]
async fn the_two_keys_clients_inject_are_dropped_for_every_tool() {
    let (server_t, client_t) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        if let Ok(running) = server().serve(server_t).await {
            let _ = running.waiting().await;
        }
    });
    let client = ().serve(client_t).await.expect("client connects");
    let tools = client.list_tools(None).await.expect("tools/list").tools;

    for tool in tools {
        let name = tool.name.to_string();
        // Never arm a real self-update from a test.
        if name == "cartog_update" {
            continue;
        }
        let mut args = serde_json::Map::new();
        args.insert("_meta".into(), serde_json::json!({ "progressToken": 1 }));
        args.insert("random_string".into(), "x".into());
        args.insert("db".into(), "/other/db.sqlite".into());

        let outcome = client
            .call_tool(CallToolRequestParams::new(name.clone()).with_arguments(args))
            .await;

        let text = match outcome {
            Ok(r) => format!("{:?}", r.content),
            Err(e) => e.to_string(),
        };
        assert!(text.contains("unknown field `db`"), "{name}: {text}");
    }
}
