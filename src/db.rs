use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

#[derive(Debug)]
struct DB {
    pool: Pool<Postgres>,
}

// pub trait FeedRepository {
//     async fn get_feed(&self, url: &str) -> Feed;
//     async fn get_feeds(&self, urls: &[String]) -> Vec<Feed>;
//
//     async fn add_feed(&self, url: &str) -> bool;
//     async fn add_feeds(&self, urls: &[String]) -> Vec<bool>;
//
//     async fn update_feed(&self, feed: Feed) -> bool;
//     async fn update_feeds(&self, feeds: Vec<Feed>) -> Vec<bool>;
//
//     async fn delete_feed(&self, url: &str) -> bool;
//     async fn delete_feeds(&self, urls: &[String]) -> bool;
// }

impl DB {
    pub async fn new(connection_string: String) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&connection_string)
            .await?;

        Self {}
    }
}

fn test() {
    let db = DB::new("test");
}
