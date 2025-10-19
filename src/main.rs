#![allow(dead_code)]
use std::{fmt, fs, io::Read};
use base64::{Engine as _, engine::general_purpose};
use clipboard::ClipboardContext;
use clipboard::ClipboardProvider;
fn default_string_vec() -> Vec<String> {
    Vec::new()
}
#[derive(Parser, Debug, Default)]
#[command(author, version, about, long_about = None)]
pub struct MyArgs {
    /// paths to the images
    #[arg(short, long, num_args = 1.., value_delimiter = ' ', default_values_t = default_string_vec())]
    pub paths: Vec<String>,

}

impl fmt::Display for MyArgs {
    
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Format the Vec<String> as a comma-separated list
        write!(f, "MyArgs {{ paths: [{}] }}", self.paths.join(", "))
    }
}
use clap::Parser;

fn main() {
    let myargs = MyArgs::parse();
    let paths: Vec<String> = myargs.paths;
    let mut my_base64_strings: Vec<String> = Vec::new();
    println!("{:?}", paths);
    for a in paths {
        let temp_file = read_file_and_return_it(a);
        my_base64_strings.push(
            convert_to_base64(temp_file)
        )
    }
    // println!("{:?}", my_base64_strings);
    let mut final_string: String = String::from("\"images_to_add\": [");
    for (i, res) in my_base64_strings.iter().enumerate() {
        if i != 0 {
            final_string += ", ";
        }
        final_string += "\"";
        final_string += res;
        final_string += "\"";
    }
    final_string += "]";
    // println!("{}", final_string);
    copy_to_clipboard(final_string)
}

fn read_file_and_return_it(file_path: String)-> std::vec::Vec<u8>{
    // Read the file content
    let mut file = fs::File::open(file_path).unwrap();
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    content
}

fn convert_to_base64(image_vec: std::vec::Vec<u8>)-> String{
    general_purpose::STANDARD_NO_PAD.encode(image_vec)
}

fn copy_to_clipboard(info: String){
    let mut ctx: ClipboardContext = ClipboardProvider::new().unwrap();
    ctx.set_contents(info).unwrap();
}
