mod modules;
use std::process::exit;

use modules::{configuration, prompt::output::MessagePrompt};
fn main() {
    /* TODO:
       [Modules]
       *Configuration*
       - double check error handling (with the Path's specifically)
       - write unit tests (optional, for now)
    */

    /* TODO:
       [Main]
        - setup main logic
        - do error handling
    */
    /* TODO:
       [Repo]
        - write documentation in readme.
        - create the wiki page.
        - organize a few more things.
    */
    let parsed_configuration = match configuration::parse::parse_configuration() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("failed to parse the configuration file.\nReceived reason:\n\n {e}");
            exit(1);
        }
    };

    if parsed_configuration.show.show_welcome() {
        println!("{}\n", parsed_configuration.intro.string());
    }
    if parsed_configuration.show.show_message() {
        println!("{}\n", parsed_configuration.prompt.string());
    }
    if parsed_configuration.show.show_system_information() {
        println!("{}\n", parsed_configuration.system_information.string());
    }
}
