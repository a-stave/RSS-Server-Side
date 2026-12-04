use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

//We need sqlx::FromRow to convert query result into struct
#[derive(Debug, sqlx::FromRow)]
pub struct Feed {
    pub id: i64,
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
    //
    async fn get_feed(&self, url: &str) -> Result<Option<Feed>, sqlx::Error>;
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

//impl FeedRepository for DB {
//async fn get_feed(&self, url: &str) -> Result<Option<Feed>, sqlx::Error> {
//... Query
//}
//}

//Temp test with placeholder connection string
async fn test() -> Result<(), sqlx::Error> {
    let connection_string = "postgres://user:password@localhost";

    let _db = DB::new(connection_string.to_string()).await?;

    Ok(())
}
