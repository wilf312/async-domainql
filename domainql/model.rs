use async_graphql::*;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
enum 状態 {
    発送済,
}

#[derive(SimpleObject)]
struct 受注 {
    客户: String,
    상태: 状態,
    #[graphql(name = "𠮷２")]
    code: i32,
}

pub struct Query;

#[Object]
impl Query {
    async fn 注文(&self, 番号: String) -> 受注 {
        受注 {
            客户: 番号,
            상태: 状態::発送済,
            code: 42,
        }
    }
}
