mod palettes;
pub mod plotter;
pub mod ser_deser;
pub mod summaries;
pub mod views;

use crate::financial::{AccountType, Currency, EntityType};
use crate::table_records::*;
use crate::FINANCIAL_DATABASE_URL;
use jiff::{civil::Date, Zoned};
use sqlx::{migrate::MigrateDatabase, sqlite::SqlitePool, Sqlite};
use std::io::Cursor;
use std::path::Path;
use std::fs;
use strum::IntoEnumIterator;
use tokio::runtime::Runtime;

const BASE_CURRENCY: Currency = Currency::EUR;
const DATE_FORMAT: &str = "%Y-%m-%d";

#[derive(Clone)]
pub struct FinancialDataBase {
    pool: SqlitePool,
}

#[derive(Debug, serde::Deserialize, Clone)]
struct ECBRecord {
    #[serde(rename = "TIME_PERIOD")]
    date: String,
    #[serde(rename = "OBS_VALUE")]
    value: Option<f64>,  // days with no observation
}

impl FinancialDataBase {
    async fn first_boot(financial_database_url: &str) -> Result<SqlitePool, sqlx::Error> {
        fs::create_dir_all("./data").expect("Failed to create data/ directory!");
        Sqlite::create_database(financial_database_url).await.expect("Attempted to create new SQLite database, but there already exists one! This should never happen.");
        println!("New database created!");
        let pool = SqlitePool::connect(financial_database_url).await?;
        let mut transaction = pool.begin().await?;

        // initalization of all six tables
        sqlx::query_file!("src/queries/table_creation/create_account_table.sql")
            .execute(&mut *transaction)
            .await?;
        sqlx::query_file!("src/queries/table_creation/create_entity_table.sql")
            .execute(&mut *transaction)
            .await?;
        sqlx::query_file!("src/queries/table_creation/create_expense_table.sql")
            .execute(&mut *transaction)
            .await?;
        sqlx::query_file!("src/queries/table_creation/create_fund_movement_table.sql")
            .execute(&mut *transaction)
            .await?;
        sqlx::query_file!("src/queries/table_creation/create_income_table.sql")
            .execute(&mut *transaction)
            .await?;
        sqlx::query_file!("src/queries/table_creation/create_party_table.sql")
            .execute(&mut *transaction)
            .await?;

        // now populate the empty tables
        let account_table_path = Path::new("data/account_table.csv");
        if account_table_path.exists() {
            let mut reader = csv::Reader::from_path(account_table_path).unwrap();
            for result in reader.deserialize() {
                let account_record: AccountRecord = result.unwrap();
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_accounts.sql",
                    account_record.account_id,
                    account_record.name,
                    account_record.country,
                    account_record.currency,
                    account_record.account_type,
                    account_record.initial_balance,
                    account_record.creation_date,
                )
                .execute(&mut *transaction)
                .await?;
            }
        } else {
            let account_name: String = String::from("Unknown");
            let account_country: String = String::from("Unknown");
            let account_currency: String = Currency::default().to_string();
            let account_type: String = AccountType::default().to_string();
            let account_creation_date: String = Zoned::now().date().strftime(DATE_FORMAT).to_string();
            sqlx::query_file!(
                "src/queries/insertion/insert_into_accounts.sql",
                0i64,
                account_name,
                account_country,
                account_currency,
                account_type,
                0.0f64,
                account_creation_date,
            )
            .execute(&mut *transaction)
            .await?;
        }

        let entity_table_path = Path::new("data/entity_table.csv");
        if entity_table_path.exists() {
            let mut reader = csv::Reader::from_path(entity_table_path).unwrap();
            for result in reader.deserialize() {
                let entity_record: EntityRecord = result.unwrap();
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_entities.sql",
                    entity_record.entity_id,
                    entity_record.name,
                    entity_record.country,
                    entity_record.entity_type,
                    entity_record.entity_subtype,
                    entity_record.creation_date,
                )
                .execute(&mut *transaction)
                .await?;
            }
        } else {
            // create bogus entity
            let entity_name: String = String::from("Unknown");
            let entity_country: String = String::from("Unknown");
            let entity_type: String = EntityType::default().to_string();
            let entity_subtype: String = String::from("");
            let entity_creation_date: String = Zoned::now().date().strftime(DATE_FORMAT).to_string();
            sqlx::query_file!(
                "src/queries/insertion/insert_into_entities.sql",
                0i64,
                entity_name,
                entity_country,
                entity_type,
                entity_subtype,
                entity_creation_date,
            )
            .execute(&mut *transaction)
            .await?;
        }

        let party_table_path = Path::new("data/party_table.csv");
        if party_table_path.exists() {
            let mut reader = csv::Reader::from_path(party_table_path).unwrap();
            for result in reader.deserialize() {
                let record: PartyRecord = result.unwrap();
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_parties.sql",
                    record.party_id,
                    record.creation_date,
                )
                .execute(&mut *transaction)
                .await?;
            }
        }

        let expense_table_path = Path::new("data/expense_table.csv");
        if expense_table_path.exists() {
            let mut reader = csv::Reader::from_path(expense_table_path).unwrap();
            for result in reader.deserialize() {
                let expense_record: ExpenseRecord = result.unwrap();
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_expenses.sql",
                    expense_record.expense_id,
                    expense_record.value,
                    expense_record.currency,
                    expense_record.date,
                    expense_record.category,
                    expense_record.subcategory,
                    expense_record.description,
                    expense_record.entity_id,
                    expense_record.party_id,
                )
                .execute(&mut *transaction)
                .await?;
            }
        }

        let fund_movement_table_path = Path::new("data/fund_movement_table.csv");
        if fund_movement_table_path.exists() {
            let mut reader = csv::Reader::from_path(fund_movement_table_path).unwrap();
            for result in reader.deserialize() {
                let record: FundMovementRecord = result.unwrap();
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_fund_movements.sql",
                    record.fund_movement_id,
                    record.fund_movement_type,
                    record.value,
                    record.currency,
                    record.date,
                    record.account_id,
                    record.party_id,
                )
                .execute(&mut *transaction)
                .await?;
            }
        }

        let income_table_path = Path::new("data/income_table.csv");
        if income_table_path.exists() {
            let mut reader = csv::Reader::from_path(income_table_path).unwrap();
            for result in reader.deserialize() {
                let record: IncomeRecord = result.unwrap();
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_incomes.sql",
                    record.income_id,
                    record.value,
                    record.currency,
                    record.date,
                    record.category,
                    record.subcategory,
                    record.description,
                    record.entity_id,
                    record.party_id,
                )
                .execute(&mut *transaction)
                .await?;
            }
        }
        transaction.commit().await?;

        Ok(pool)
    }
    
    async fn init_date_table(pool: &SqlitePool, start_date_string: &String, end_date_string: &String) -> Result<(), sqlx::Error> {
        // fills up the date table with dates from start_date_string up to end_date_string, with no gaps
        let mut current_date: Date = Date::strptime("%Y-%m-%d", &start_date_string).unwrap();
        let end_date: Date = Date::strptime("%Y-%m-%d", &end_date_string).unwrap();
        let mut transaction = pool.begin().await?;
        
        while current_date <= end_date {
            let current_date_string: String = current_date.strftime(DATE_FORMAT).to_string();
            sqlx::query_file!(
                "src/queries/insertion/insert_into_dates.sql",
                current_date_string
            )
            .execute(&mut *transaction)
            .await?;
        
            current_date = current_date.tomorrow().unwrap();
        }
        
        transaction.commit().await
    }
    
    async fn update_ecb_exchange_table(
            pool: &SqlitePool, 
            currency_to: String,
            start_date: String
        ) -> Result<(), sqlx::Error> {
        // fetches the ECB data, reads the csv, and inserts the new data
        let mut currency_from: String = BASE_CURRENCY.to_string();
        let mut currency_to: String = currency_to.clone();
        let url = format!(
            "https://data-api.ecb.europa.eu/service/data/EXR/D.{}.{}.SP00.A?format=csvdata&detail=dataonly&startPeriod={}",
            currency_to,
            currency_from,
            start_date
        );

        // if the request fails (e.g., due to no internet connection) then abort update
        match reqwest::get(url).await {
            Err(_e) => {Ok(())},
            Ok(response) => {
                let csv_data = response.bytes().await.unwrap();
                let cursor = Cursor::new(csv_data.clone());
                let mut reader = csv::Reader::from_reader(cursor);
                let records = reader.deserialize::<ECBRecord>();
                let mut transaction = pool.begin().await?;
                
                for result in records {
                    let record: ECBRecord = result.expect("Corrupted record in the ECB csv");
                    let record_date: String = record.date;
                    if let Some(value) = record.value {
                        let mut record_value: f64 = value;
                    
                        for _ in 0..2 {
                            let id: String =
                                format!("{}_{}_{}", record_date, currency_from, currency_to);
                            sqlx::query_file!(
                                "src/queries/insertion/insert_into_ecb_exchanges.sql",
                                id,
                                record_date,
                                currency_from,
                                currency_to,
                                record_value
                            )
                            .execute(&mut *transaction)
                            .await?;

                            let temp: String = currency_from;
                            currency_from = currency_to;
                            currency_to = temp;
                            record_value = 1.0 / record_value;
                        }
                    }
                }
                transaction.commit().await
            }
        }
    }

    async fn init_currency_exchange(pool: &SqlitePool) -> Result<(), sqlx::Error> {
        let earliest_calendar_day_string: String = String::from("2024-01-01");
        let latest_calendar_day_string: String = String::from("2039-12-31");
        
        // first: create necessary tables:
        //      - EBC exchange rates table (raw data, with holes in the timeline)
        //      - date table (just a table with all dates, no holes)
        //      - currency exchange table (dropped and recreated each time)
        sqlx::query_file!("src/queries/table_creation/create_ecb_exchange_table.sql")
            .execute(pool)
            .await?;
            
        sqlx::query_file!("src/queries/table_creation/create_date_table.sql")
            .execute(pool)
            .await?;
        
        let date_table_rowcount: i64 =
            sqlx::query!("select count(1) as rowcount from dates")
                .fetch_one(pool)
                .await?
                .rowcount;          
            
        if date_table_rowcount == 0i64 {
            FinancialDataBase::init_date_table(
                &pool,
                &earliest_calendar_day_string,
                &latest_calendar_day_string
            )
            .await?;
        }     

        sqlx::query!("delete from currency_exchanges where date > (select max(date) from ecb_exchanges)")
            .execute(pool)
            .await?;

        sqlx::query_file!("src/queries/table_creation/create_currency_exchange_table.sql")
            .execute(pool)
            .await?;
        
        let today: String = Zoned::now().date().strftime(DATE_FORMAT).to_string();
        for other_currency in Currency::iter() {
            let currency_from: String = BASE_CURRENCY.to_string();
            let currency_to: String = other_currency.to_string();
            
            if other_currency == BASE_CURRENCY {
                    sqlx::query_file!(
                    "src/queries/insertion/insert_into_currency_exchanges_base_currency.sql",
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to
                )
                .execute(pool)
                .await?;
            } else {                    
                let last_date: String =
                    match sqlx::query!("select max(date) as max_date from ecb_exchanges where currency_to = ?", currency_to)
                        .fetch_one(pool)
                        .await
                        {
                            Ok(row) => match row.max_date {
                                Some(date) => date,
                                None => earliest_calendar_day_string.clone(),
                            },
                            Err(_e) => earliest_calendar_day_string.clone(), // start of the time series
                        };
                
                let start_date: String = match last_date == earliest_calendar_day_string {
                    true => {last_date.clone()},  // start that same date
                    false => {  // start the day after the last observation
                        Date::strptime("%Y-%m-%d", &last_date)
                            .unwrap()
                            .tomorrow()
                            .unwrap()
                            .strftime("%Y-%m-%d")
                            .to_string()
                    },
                };
                
                if start_date <= today {
                    FinancialDataBase::update_ecb_exchange_table(
                        &pool, 
                        currency_to.clone(),
                        start_date
                    ).await?;
                }

                // first for from->to
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_currency_exchanges_other_currency.sql",
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to
                )
                .execute(pool)
                .await?;
                
                // now the same, but for to->from
                sqlx::query_file!(
                    "src/queries/insertion/insert_into_currency_exchanges_other_currency.sql",
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from,
                    currency_to,
                    currency_from
                )
                .execute(pool)
                .await?;
            }
        }
        Ok(())
    }

    pub(crate) async fn init(
        financial_database_url: &str,
    ) -> Result<FinancialDataBase, sqlx::Error> {
        let pool: SqlitePool = match Sqlite::database_exists(financial_database_url).await? {
            true => {
                println!("Connecting to existing database!");
                SqlitePool::connect(financial_database_url).await?
            }
            false => {
                println!("Creating new database!");
                FinancialDataBase::first_boot(financial_database_url).await?
            }
        };

        FinancialDataBase::init_currency_exchange(&pool).await?;

        Ok(FinancialDataBase { pool })
    }
}

impl Default for FinancialDataBase {
    fn default() -> Self {
        Runtime::new().unwrap().block_on(async {
            Self::init(FINANCIAL_DATABASE_URL)
                .await
                .expect("Pray Tux this never happens")
        })
    }
}
