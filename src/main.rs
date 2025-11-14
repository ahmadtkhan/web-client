use serde_json::{self, Value};
use std::collections::BTreeMap;
use std::error;
use structopt::StructOpt;
use url::{ParseError, Url};

#[derive(StructOpt, Debug)]
#[structopt(name = "basic")]
struct Opt {
    #[structopt(short, long, parse(from_occurrences))]
    verbose: u8,

    #[structopt(short = "X")]
    method: Option<String>,

    #[structopt(short = "d")]
    data: Option<String>,

    // CHANGED: --json now TAKES a value (the JSON body) and implies POST
    #[structopt(
        long,
        help = "Send JSON body; implies POST. Usage: --json '<JSON>' <url>"
    )]
    json: Option<String>,

    /// URL to request (positional)
    #[structopt(index = 1)]
    url: String,
}

fn parse_url(url: String) -> Result<(), ParseError> {
    let url = Url::parse(&url)?;
    println!("Scheme: {}", url.scheme());
    println!("Host: {}", url.host_str().unwrap_or(""));
    println!("Path: {}", url.path());
    println!("Query: {}", url.query().unwrap_or(""));
    println!("Fragment: {}", url.fragment().unwrap_or(""));
    Ok(())
}

fn sort_json(v: &Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (k, vv) in map {
                sorted.insert(k.clone(), sort_json(vv));
            }
            serde_json::to_value(sorted).unwrap()
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_json).collect()),
        _ => v.clone(),
    }
}

async fn implement_get(url_str: &str) -> Result<(), Box<dyn error::Error>> {
    let parsed = Url::parse(url_str)?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        println!(
            "{}",
            serde_json::json!({"Error": "The URL does not have a valid base protocol."})
        );
        return Ok(());
    }

    println!("Requesting URL: {}", url_str);
    println!("Method: GET");

    let client = reqwest::Client::new();
    let body = client.get(url_str).send().await?.text().await?;
    println!("GET Response Body: {}", body);
    Ok(())
}

async fn implement_post(opt: &Opt) -> Result<(), Box<dyn error::Error>> {
    use reqwest::header::CONTENT_TYPE;

    println!("Requesting URL: {}", opt.url);
    println!("Method: POST");

    let client = reqwest::Client::new();

    if let Some(json_str) = opt.json.as_deref() {
        // Panic on invalid JSON exactly as required
        let v: Value =
            serde_json::from_str(json_str).unwrap_or_else(|e| panic!("Invalid JSON: {:?}", e));

        // Echo input JSON (sorted keys, single line)
        let sorted_in = sort_json(&v);
        println!("JSON: {}", serde_json::to_string(&sorted_in).unwrap());

        // Send JSON (no reqwest json feature needed)
        let resp_text = client
            .post(&opt.url)
            .header(CONTENT_TYPE, "application/json")
            .body(serde_json::to_string(&v)?)
            .send()
            .await?
            .text()
            .await?;

        // Pretty-print sorted JSON response
        let resp_json: Value = serde_json::from_str(&resp_text)?;
        let sorted_out = sort_json(&resp_json);
        println!("Response body (JSON with sorted keys):");
        println!("{}", serde_json::to_string_pretty(&sorted_out).unwrap());
    } else {
        // Fallback: raw body via -d (or empty)
        let body_str = opt.data.clone().unwrap_or_default();
        let resp_text = client
            .post(&opt.url)
            .body(body_str)
            .send()
            .await?
            .text()
            .await?;
        println!("Response body:");
        println!("{}", resp_text);
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    let opt = Opt::from_args();
    println!("{:#?}", opt);

    let req_url = match parse_url(opt.url.clone()) {
        Ok(()) => opt.url.clone(),
        Err(_) => {
            eprintln!("Invalid URL");
            return;
        }
    };
    if opt.json.is_some() || matches!(opt.method.as_deref(), Some("POST")) {
        if let Err(e) = implement_post(&opt).await {
            eprintln!("{}", e);
        }
    } else {
        if let Err(e) = implement_get(&req_url).await {
            eprintln!("{}", e);
        }
    }
}

/*
use serde_json::{self, Value};
use std::collections::BTreeMap;
use std::error;
use structopt::StructOpt;
use url::{ParseError, Url};

#[derive(StructOpt, Debug)]
#[structopt(name = "basic")]
struct Opt {
    #[structopt(short, long, parse(from_occurrences))]
    verbose: u8,

    #[structopt(short = "X")]
    method: Option<String>,

    #[structopt(short = "d")]
    data: Option<String>,

    #[structopt(long)]
    json: bool,

    #[structopt(index = 1)]
    url: String,
}

fn parse_url(url: String) -> Result<(), ParseError> {
    let url = Url::parse(&url)?;
    //println!("Scheme: {}", url.scheme());
    //println!("Host: {}", url.host_str().unwrap_or(""));
    //println!("Path: {}", url.path());
    //println!("Query: {}", url.query().unwrap_or(""));
    //println!("Fragment: {}", url.fragment().unwrap_or(""));
    Ok(())
}

fn sort_json(v: &Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (k, vv) in map {
                sorted.insert(k.clone(), sort_json(vv));
            }
            serde_json::to_value(sorted).unwrap()
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_json).collect()),
        _ => v.clone(),
    }
}

async fn implement_get(url_str: &str) -> Result<(), Box<dyn error::Error>> {
    let parsed = Url::parse(url_str)?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        println!(
            "{}",
            serde_json::json!({"Error": "The URL does not have a valid base protocol."})
        );
        return Ok(());
    }

    println!("Requesting URL: {}", url_str);
    println!("Method: GET");

    let client = reqwest::Client::new();
    let body = client.get(url_str).send().await?.text().await?;
    println!("GET Response Body: {}", body);
    Ok(())
}

async fn implement_post(opt: &Opt) -> Result<(), Box<dyn error::Error>> {
    println!("Requesting URL: {}", opt.url);
    println!("Method: POST");

    let client = reqwest::Client::new();

    if opt.json {
        let data_str = opt.data.as_deref().unwrap_or("{}");
        let v: Value =
            serde_json::from_str(data_str).unwrap_or_else(|e| panic!("Invalid JSON: {:?}", e));
        let sorted_in = sort_json(&v);
        println!("JSON: {}", serde_json::to_string(&sorted_in).unwrap());
        let resp = client.post(&opt.url).json(&v).send().await?;
        let resp_json: Value = resp.json().await?;
        let sorted_out = sort_json(&resp_json);
        println!("Response body (JSON with sorted keys):");
        println!("{}", serde_json::to_string_pretty(&sorted_out).unwrap());
    } else {
        let body_str = opt.data.clone().unwrap_or_default();
        let resp = client.post(&opt.url).body(body_str).send().await?;
        let text = resp.text().await?;
        println!("Response body:");
        println!("{}", text);
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    let opt = Opt::from_args();

    let url_info = parse_url(opt.url.clone());
    let req_url = match url_info {
        Ok(()) => opt.url.clone(),
        Err(_) => {
            eprintln!("Invalid URL");
            return;
        }
    };

    match opt.method.as_deref() {
        Some("POST") => {
            if let Err(e) = implement_post(&opt).await {
                eprintln!("{}", e);
            }
        }
        _ => {
            if let Err(e) = implement_get(&req_url).await {
                eprintln!("{}", e);
            }
        }
    }
}
*/
