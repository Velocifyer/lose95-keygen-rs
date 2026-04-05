#![warn(clippy::pedantic)]
#![allow(
    clippy::redundant_else,
    reason = "Redundant else makes the code easier to read in most cases"
)]
#![warn(clippy::cargo)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::must_use_candidate, reason = "I dont know what `#must_use` means")]
use lose95_keygen_rs::{gen_oem, gen_retail};
use std::env;
use eat::eat::eat;
/*
Copyright 2025,2026 𝕍𝕖𝕝𝕠𝕔𝕚𝕗𝕪𝕖𝕣

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License unless otherwise specified.
   You may obtain a copy of the License in the file license.apache or at

       https://www.apache.org/licenses/LICENSE-2.0

   Unless agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
 */
/*
Copyright (c) 2025,2026 𝕍𝕖𝕝𝕠𝕔𝕚𝕗𝕪𝕖𝕣

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the " Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next paragraph) shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
*/

// Velocifyer may use this software and its documentation under any license he wants, including the CC0 license and the BSD 0 clause license.
fn main() {
    const RETAIL: Option<usize> = Some(0);
    const OEM: Option<usize> = Some(1);
    const VERSION: Option<usize> = Some(2);
    const HELP: Option<usize> = Some(3);
    const ALL: Option<usize> = Some(255);
    const PROGRAM_VERSION: &str = "Not a published version!";
    let args: Vec<String> = env::args().collect();
    let mut version: u8 = 0;
    let mut command_selection = ALL;
    if args.len() > 1 {
        version = args[1].trim().parse().expect("8381374 version is not valid");
        if args.len() > 2 {
            command_selection = command_ifyer::what_to_execute(0, &args[2], &["Retail", "OEM", "version", "help"], true); //`all_is_255` must stay true to maintain backwards compatability,
            if args[2] == "--version" || args[1] == "--version"{
                command_selection = VERSION;
            }
            if args[2] == "--help" || args[1] == "--help"{
                command_selection = HELP;
            }
        }
    }
    eat(args);
    assert!(!(command_selection > Some(4) && command_selection != Some(255)) && command_selection != None,
        "170989488 This command is not avalible in this version of lose95-keygen-rs.");
    assert!(version == 0, "3781596 version not supported");
    if command_selection == RETAIL || command_selection == ALL {
        if command_selection == ALL {
            print!("Retail key: ");
        }
        println!("{}", gen_retail(0));
    }
    if command_selection == OEM || command_selection == ALL {
        if command_selection == ALL {
            print!("OEM key: ");
        }
        println!("{}", gen_oem(0));
    }
    if command_selection == VERSION {
        println!("lose95-keygen-rs {PROGRAM_VERSION}");
    }
    if command_selection == HELP {
        println!("lose95-keygen-rs {PROGRAM_VERSION}"                    );
        println!("SYNTAX: 0 (command)"                                   );
        println!("The following commands are avalible."                  );
        println!("  Retail (aka 0):  Outputs a retail key."              );
        println!("  OEM (aka 1):     Outputs a OEM key."                 );
        println!("  ALL (aka 255):   Outputs a retail key and a OEM key.");
        println!("  Version (aka 2): Outputs the version."               );
        println!("  HELP (aka 3):    Outputs this text."                 );
        println!("The behaviour with no arguments is undefined."         );
        println!("OBVIOUSLY THIS SOFTWARE AND ITS DOCUMENTATION DOES NOT HAVE A WARRANTY AND I AM NOT RESPONSIBLE FOR YOUR USE OF IT!");
        println!("lose95-keygen-rs and its documentation IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.");
    }
}
