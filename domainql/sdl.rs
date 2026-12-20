use async_graphql::{EmptyMutation, EmptySubscription, Schema};

mod model;

fn main() {
    let schema = Schema::new(model::Query, EmptyMutation, EmptySubscription);
    print!("{}", schema.sdl());
}
