use super::configuration::settings;
use super::systemclock;
use sysinfo;

#[doc(hidden)]

/*
* Handle the colors of each message item. The prompt is broken up into
* 3 sections:
* - Welcome message
* -
*
* Welcome message:
* `= Welcome, {username}@{hostname}! =`
*
*
*
*
*
*
*
*/

/* Global Variables*/
pub struct Configuration {
    username: settings::WelcomeMessage,
    random_prompt: settings::TextMessage,
    system_information: settings::SystemSection,
}

impl Prompt {
    pub fn new() -> Prompt {
        //! Creates a new prompt
        Prompt {}
    }
}
