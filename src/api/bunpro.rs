use anyhow::Result;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

const BUNPRO_URL: &str = "https://api.bunpro.jp/api/frontend/user/due";

#[derive(Deserialize, Serialize, Debug)]
pub struct BunProAPIData {
    pub total_due_grammar: u16,
    pub total_due_vocab: u16,
}

impl Default for BunProAPIData {
    fn default() -> Self {
        Self {
            total_due_grammar: 0,
            total_due_vocab: 0,
        }
    }
}

pub async fn get_bunpro_token(
    client: &reqwest::Client,
    email: &str,
    password: &str,
) -> Result<String> {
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

pub async fn get_bunpro_reviews(frontend_token: String) -> Result<BunProAPIData> {
    let client = reqwest::Client::new();
    let response = client
        .get(BUNPRO_URL)
        .header("authorization", format!("Token token={}", frontend_token))
        .send()
        .await?
        .json::<BunProAPIData>()
        .await?;
    Ok(response)
}
