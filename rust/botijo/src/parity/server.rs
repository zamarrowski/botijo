use super::{fixtures, options_in as options_of};
use crate::{
    Options,
    server::{options_in, url},
};

/// What an address says that [`Options`] cannot hold as it was written.
const SAID_OTHERWISE: [(&str, &str); 3] =
    [("state=nope&", ""), ("ff7f32", "tangerine"), ("3b6cff", "cobalt")];

#[test]
fn should_read_and_write_the_same_addresses() {
    for mut entry in fixtures("urls") {
        let query = entry["query"].as_str().expect("an address").to_owned();
        let address = entry["url"].as_str().expect("an address").to_owned();

        if entry["options"]["state"] == "nope" {
            entry["options"]["state"] = "idle".into();
        }

        let options: Options = options_of(&entry);
        let ours = SAID_OTHERWISE.iter().fold(address, |text, (web, rust)| text.replace(web, rust));

        assert_eq!(options_in(&query), options, "{query}");
        assert_eq!(options_in(&ours), options, "{ours}");
        assert_eq!(url("https://bots.example/bot/", &options), ours);
    }
}
