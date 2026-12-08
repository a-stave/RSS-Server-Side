use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

//We need sqlx::FromRow to convert query result into struct
#[derive(Debug, sqlx::FromRow)]
pub struct Feed {
    pub id: i32, //was i64
    pub url: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub content_hash: String,
    pub last_checked: i64,
}

//Stores a pool of connections to the DB
#[derive(Debug)]
pub struct DB {
    pool: Pool<Postgres>,
}

pub trait FeedRepository {
    //Get a feed by its URL
    async fn get_feed(&self, url: &str) -> Result<Option<Feed>, sqlx::Error>;
    //Get feeds by their URLs
    async fn get_feeds(&self, urls: &[String]) -> Result<Vec<Feed>, sqlx::Error>;
    //
    //     async fn add_feed(&self, url: &str) -> bool;
    //     async fn add_feeds(&self, urls: &[String]) -> Vec<bool>;
    //
    //     async fn update_feed(&self, feed: Feed) -> bool;
    //     async fn update_feeds(&self, feeds: Vec<Feed>) -> Vec<bool>;
    //
    //     async fn delete_feed(&self, url: &str) -> bool;
    //     async fn delete_feeds(&self, urls: &[String]) -> bool;
}

impl DB {
    //Create new DB session with the connection string
    //Async to wait for the connection, up to 5 connections in the pool.
    //
    //Returns:
    //  Ok(DB) for succsess
    //  Err(sqlx::Error) for failure
    pub async fn new(connection_string: String) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&connection_string)
            .await?;

        Ok(Self { pool })
    }
}

impl FeedRepository for DB {
    async fn get_feed(&self, url: &str) -> Result<Option<Feed>, sqlx::Error> {
        let feed = sqlx::query_as::<_, Feed>("SELECT * FROM feeds WHERE url = $1")
            .bind(url)
            .fetch_optional(&self.pool)
            .await?;

        Ok(feed)
    }

    async fn get_feeds(&self, urls: &[String]) -> Result<Vec<Feed>, sqlx::Error> {
        let feeds = sqlx::query_as::<_, Feed>("SELECT * FROM feeds WHERE url = ANY($1)")
            .bind(urls)
            .fetch_all(&self.pool)
            .await?;

        Ok(feeds)
    }
}

//-------- Testing suite -------------
#[cfg(test)]
mod tests {
    //bring all items from parent mod into scope
    use super::*;
    #[test]
    fn basic_test() {
        assert_eq!(2 + 2, 4);
    }

    //asynchronous
    #[tokio::test]
    async fn test_get_feed() {
        let connection_string = std::env::var("DATABASE_URL").expect("DATABASE_URL has to be set");
        let db = DB::new(connection_string)
            .await
            .expect("Failed to connect to database");
        let url = "https://example.com/rss";

        let result = db.get_feed(url).await.expect("Database query failed");

        assert!(result.is_some());

        let feed = result.unwrap();

        assert_eq!(feed.url, url);
    }

    #[tokio::test]
    async fn test_get_feed_not_found() {
        let connection_string = std::env::var("DATABASE_URL").expect("DATABASE_URL need to be set");
        let db = DB::new(connection_string)
            .await
            .expect("Failed to connect to db");
        let result = db
            .get_feed("https://doesnt-exist.com/rss")
            .await
            .expect("Database query failed");

        assert!(result.is_none());
    }
}
