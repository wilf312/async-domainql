use async_graphql::*;

#[path = "../domainql/model.rs"]
mod model;
use model::Query;

#[tokio::test]
async fn domainql_sdl_and_execution() {
    let schema = Schema::new(Query, EmptyMutation, EmptySubscription);
    let sdl = schema.sdl();
    parser::parse_schema(&sdl).unwrap();
    for expected in [
        "type 受注",
        "注文(番号: String!): 受注!",
        "客户: String!",
        "상태: 状態!",
        "𠮷２: Int!",
        "発送済",
    ] {
        assert!(sdl.contains(expected), "{sdl}");
    }
    let request = Request::new(
        "query 照会($番号: String!) { 注文(番号: $番号) { ...詳細 } }
         fragment 詳細 on 受注 { が: 客户 か\u{3099}: 𠮷２ 상태 }",
    )
    .variables(Variables::from_json(serde_json::json!({"番号": "A1"})));
    let response = schema.execute(request).await.into_result().unwrap();
    assert_eq!(
        response.data.into_json().unwrap(),
        serde_json::json!({
            "注文": {"が": "A1", "か\u{3099}": 42, "상태": "発送済"}
        })
    );
}

#[test]
fn domainql_boundaries() {
    for name in [
        "顧客",
        "客户",
        "고객",
        "ー",
        "order番号２",
        "か\u{3099}",
        "𠮷",
        "\u{33479}",
        "힣",
        "々",
        "〇",
    ] {
        parser::parse_query(format!("{{ {name} }}")).unwrap();
        parser::parse_schema(format!("type Query {{ {name}: Int }}")).unwrap();
    }
    for name in [
        "２件",
        "\u{3099}名",
        "顧\u{200b}客",
        "😀",
        "πόλη",
        "\u{3347a}",
        "\u{d7a4}",
    ] {
        assert!(
            parser::parse_query(format!("{{ {name} }}")).is_err(),
            "{name}"
        );
        assert!(
            parser::parse_schema(format!("type Query {{ {name}: Int }}")).is_err(),
            "{name}"
        );
    }
    for input in ["{ f(x: 1顧客) }", "{ f(x: 1.0円) }", "query顧客 { id }"] {
        assert!(parser::parse_query(input).is_err(), "{input}");
    }
    assert!(parser::parse_query("fragment顧客 on Query { id }").is_err());
    assert!(parser::parse_schema("type顧客 { id: Int }").is_err());
    assert!(parser::parse_schema("enum状態 { READY }").is_err());
    assert!(parser::parse_schema("extendtype 顧客 { id: Int }").is_err());
    parser::parse_schema("enum 状態 { true値 false値 null値 }").unwrap();
    parser::parse_query("{ 注文(状態: true値) }").unwrap();
}
