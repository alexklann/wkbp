use anyhow::Result;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

const WANIKANI_URL: &str =
    "https://api.wanikani.com/v2/assignments?immediately_available_for_review";

const BUNPRO_URL: &str = "https://api.bunpro.jp/api/frontend/user/due";

#[derive(Deserialize, Serialize, Debug)]
struct WaniKaniAPIData {
    total_count: u16,
}

#[derive(Deserialize, Serialize, Debug)]
struct BunProAPIData {
    total_due_grammar: u16,
    total_due_vocab: u16,
}

#[derive(Serialize, Deserialize)]
struct Config {
    wanikani_api_key: String,
    bunpro_email: String,
    bunpro_password: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            wanikani_api_key: String::from("your-wanikani-api-key"),
            bunpro_email: String::from("your-bunpro-email"),
            bunpro_password: String::from("your-bunpro-password"),
        }
    }
}

async fn get_bunpro_token(client: &reqwest::Client, email: &str, password: &str) -> Result<String> {
    /// Behind the scenes this does the following:
    /// 1. Open the login page for Bunpro
    /// 2. Scrape the authenticity token from that page
    /// 3. Send a form request with the user's login data and authenticity token
    /// 4. Waits for a set-cookie instruction and intercepts the frontend-token cookie.
    ///
    /// Bunpro is super stubborn when it comes to their API.
    /// The legacy Bunpro API (the one you use with the Bunpro API key in the settings) is
    /// long over-due and deprecated. Any attempted requests will return 404.
    /// This is why we're using the frontend to get a token that we can use to send
    /// requests to the dedicated frontend api of Bunpro, which has been documented extensively.

    // 1. Step: Open login page
    const LOGIN_PAGE_URL: &str = "https://bunpro.jp/users/sign_in";
    let login_page = client.get(LOGIN_PAGE_URL).send().await?.text().await?;

    // 2. Step: Scrape authenticity token from hidden input (ruby on rails does this apparently)
    let document = Html::parse_document(&login_page);
    let selector = Selector::parse("meta[name='csrf-token']").unwrap();
    let csrf_token = document
        .select(&selector)
        .next()
        .expect("No CSRF token found on login page")
        .value()
        .attr("content")
        .unwrap();

    // 3. Step: Send a form request with the email, password and csrf_token
    let params = [
        ("authenticity_token", csrf_token),
        ("user[email]", email),
        ("user[password]", password),
        ("user[remember_me]", "1"),
        ("commit", "Log in"),
    ];

    let response = client
        .post("https://bunpro.jp/users/sign_in")
        .form(&params)
        .send()
        .await?;

    let frontend_token = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .find(|v| v.to_str().unwrap_or("").contains("frontend_api_token"))
        .map(|v| {
            v.to_str()
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .split('=')
                .nth(1)
                .unwrap()
                .to_string()
        })
        .expect("frontend_api_token not found in response");

    Ok(frontend_token)
}

async fn get_wanikani_reviews(wanikani_token: &String) -> Result<()> {
    let client = reqwest::Client::new();
    let response = client
        .get(WANIKANI_URL)
        .bearer_auth(wanikani_token)
        .send()
        .await?
        .json::<WaniKaniAPIData>()
        .await?;
    println!("WaniKani | {} Reviews Ready", response.total_count);
    Ok(())
}

async fn get_bunpro_reviews(frontend_token: String) -> Result<()> {
    let client = reqwest::Client::new();
    let response = client
        .get(BUNPRO_URL)
        .header("authorization", format!("Token token={}", frontend_token))
        .send()
        .await?
        .json::<BunProAPIData>()
        .await?;
    println!(
        "Bunpro   | {} Grammar · {} Vocab",
        response.total_due_grammar, response.total_due_vocab
    );
    Ok(())
}

fn load_toml_config() -> Result<Config> {
    let config_path = dirs::config_dir()
        .expect("Could not find config directory")
        .join("wkbp")
        .join("config.toml");

    if !config_path.exists() {
        std::fs::create_dir_all(config_path.parent().unwrap())?;
        std::fs::write(&config_path, toml::to_string(&Config::default())?)?;
        eprintln!("Config created at {:?} — please fill it in.", config_path);
        std::process::exit(1);
    }

    let config: Config = toml::from_str(&std::fs::read_to_string(&config_path)?)?;
    Ok(config)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_toml_config()?;
    let client = reqwest::Client::builder()
        .cookie_store(true)
        // We don't want any redirects so that we can intercept 302 FOUND responses
        .redirect(reqwest::redirect::Policy::none())
        .build()?;

    let bunpro_token =
        get_bunpro_token(&client, &config.bunpro_email, &config.bunpro_password).await?;

    tokio::try_join!(
        get_bunpro_reviews(bunpro_token),
        get_wanikani_reviews(&config.wanikani_api_key)
    )?;
    Ok(())
}
