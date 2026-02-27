use colored::*;
use dialoguer::{Select, theme::ColorfulTheme};
use reqwest::Client;
use serde_json::Value;
use std::io::{self, Write};
use urlencoding::encode;
use figlet_rs::FIGfont;

fn print_footer() {
    print!("\x1B[s");
    print!("\x1B[999;1H");
    print!("{}", "(Press Ctrl + C to Exit)".dimmed());
    print!("\x1B[u");

    io::stdout().flush().unwrap();
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

async fn translate(text: &str, from: &str, to: &str) -> Result<String, Box<dyn std::error::Error>> {
    let encoded = encode(text);

    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl={}&tl={}&dt=t&q={}",
        from, to, encoded
    );

    let client = Client::new();
    let res = client.get(url).send().await?.text().await?;
    let json: Value = serde_json::from_str(&res)?;

    Ok(json[0][0][0].as_str().unwrap_or("Error").to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    clear_screen();

    let standard_font = FIGfont::standard().unwrap();
    let figure = standard_font.convert("Translator").unwrap();

    println!("{}\n",figure.to_string().cyan().bold());
    // println!("Example input: สวัสดี / Hello\n");

    let items = vec!["English → Thai", "Thai → English"];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select language")
        .default(0)
        .items(&items)
        .interact()?;

    let (from, to, mode_label) = match selection {
        0 => ("th", "en", "Thai → English"),
        1 => ("en", "th", "English → Thai"),
        _ => unreachable!(),
    };

    let mut last_result = String::new();

    loop {
        clear_screen();

        println!("{}\n",figure.to_string().cyan().bold());
        println!("{}\n", format!("Mode: {}", mode_label).yellow());

        if !last_result.is_empty() {
            print!("{}", "Result: ".green().bold());
            println!("{}\n", last_result.white().bold());
        }

        print_footer();

        print!("Input text: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        match translate(input, from, to).await {
            Ok(result) => {
                last_result = result;
            }
            Err(e) => {
                last_result = format!("Error: {}", e);
            }
        }
    }
}
