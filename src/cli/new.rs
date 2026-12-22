use std::{fs::{self, File}, io::Write, path::Path};
use reqwest;

async fn download_std(dir:&Path) -> Result<(),  Box<dyn std::error::Error>>{
    
    let url = "https://raw.githubusercontent.com/yusifjoe-7/Orcin/main/std.o";
    let resp = reqwest::get(url)
        .await?;

    let bytes = reqwest::get(url)
    .await?
    .error_for_status()?
    .bytes()
    .await?;

    std::fs::write(dir.join("std.o"), &bytes)?;

    Ok(())

}


pub async  fn new_project(name: &String) -> std::io::Result<()>{
    let build_dir = format!("{}/build/obj", name);
    let main_file = format!("{}/main.orn", name);

    fs::create_dir_all(&build_dir)?;

    download_std(std::path::Path::new(&build_dir)).await;

    let mut file = File::create(main_file)?;
    
    file.write_all(b"print(2 * 7 + 3);")?;

    Ok(())
}