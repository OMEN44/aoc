use reqwest::{
    blocking::Client,
    header::{COOKIE, USER_AGENT},
};

pub fn fetch_input(year: i32, day: i32) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");

    let client = Client::new();
    let res = client.get(&url)
        .header(COOKIE, "session=53616c7465645f5fd891d618fca6bf9c780809a088589fdd8225ff714238c02fc225e461904db1d49dacaa57efa917896cb9d8d8490f6e5aa286029114cd402b")
        .header(USER_AGENT, "huonswales@gmail.com")
        .send()?
        .error_for_status()?;

    let text = res.text()?;
    Ok(text)
}
