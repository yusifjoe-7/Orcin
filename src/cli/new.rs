use std::{fs::{self, File}, io::Write};
use reqwest;

async fn download_std() -> Result<(),  Box<dyn std::error::Error>>{
    
    let url = "https://https://github.com/yusifjoe-7/Orcin/std.o";
    let resp = reqwest::get(url)
        .await?;
    let bytes = resp.bytes().await?;
    fs::write("./build/obj/std.o", &bytes);

    Ok(())

}


pub async  fn new_project(name: &String) -> std::io::Result<()>{
    let build_dir = format!("{}/build/obj", name);
    let main_file = format!("{}/main.orn", name);

    fs::create_dir_all(build_dir)?;

    download_std();

    let mut file = File::create(main_file)?;
    
    file.write_all(b"print(2 * 7 + 3);")?;

    Ok(())
}