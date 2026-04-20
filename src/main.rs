use std::{fs, io};

fn main() -> io::Result<()> {
    let mut content = String::new();
    let mut file_names = Vec::<String>::new();

    for file in fs::read_dir("subs")? {
        let file = file?;
        let name = file
            .file_name()
            .into_string()
            .expect("Should easily convert OsString to String");
        let name = format!("subs/{name}");
        file_names.push(name);
    }

    file_names.sort();
    println!("{file_names:#?}");

    for file_name in &file_names[1..] {
        content.push_str(file_name);
        content.push('\n');
        content.push_str(&read_subtitles_file(file_name)?);
        content.push('\n');
    }

    fs::write("output.txt", content)?;

    Ok(())
}

fn read_subtitles_file(file_name: &str) -> io::Result<String> {
    let content = fs::read_to_string(file_name)?;
    let mut output = String::new();
    for line in content.lines().skip(2).step_by(4) {
        output.push_str(line);
        output.push('\n');
    }
    Ok(output)
}
