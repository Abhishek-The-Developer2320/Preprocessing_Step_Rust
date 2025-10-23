use polars::prelude::*;
use std::fs::File;
use std::time::Instant;



// Fill missing values in LazyFrame
fn fill_missing(lf: &LazyFrame) -> LazyFrame {
    let numeric_cols = ["age", "education_num", "hours_per_week"];
    let categorical_cols = [
        "sex", "workclass", "education", "marital_status",
        "occupation", "relationship", "race", "native_country"
    ];

    let mut lf = lf.clone();

    for &col_name in &numeric_cols {
        lf = lf.with_columns([col(col_name).fill_null(col(col_name).mean()).alias(col_name)]);
    }

    for &col_name in &categorical_cols {
        lf = lf.with_columns([col(col_name).fill_null(lit("Unknown")).alias(col_name)]);
    }

    lf
}
// C:\Users\AJ017541\Benchmark\1_read_output.csv
fn main() -> PolarsResult<()> {
    let start = Instant::now();

    // Read CSV lazily
    let lf = LazyCsvReader::new("1_read_output.csv")
    .with_has_header(true)
    .finish()?;



    // Fill missing values
    let lf = fill_missing(&lf);

    // Collect to DataFrame
    let mut df = lf.collect()?;

    // Save to CSV
    let mut out_file = File::create("2_fill_missing_output.csv")?;
    CsvWriter::new(&mut out_file).finish(&mut df)?;

    let duration = start.elapsed();
    // println!("Fill missing done in {:.2?}", duration);

    Ok(())
}
