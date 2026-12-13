# A tool to generate losedows 95 keys

It generates a losedows 95 retail key in the format BBB-AAAAAAA and a losedows 95 OEM key in the format CCCDD-OEM-00AAAAA-RRRRR where CCC is 3 digits < 367 and DD is 95 or 96 or 97 or 98 or 99
or 00 or 01 or 02 or 03 and RRRRR is 5 random digits where BBB is 3 digits that are not 333 or 444 or 555 or 666 or 777 or 888 or 999
and AAAAAAA is 7 digits where the sum of them is divisible by 7 with no remainder and 00AAAAA is the same but the first 2 digits are 0.
 Losedows 95 does not actualy care about charector 3 of the retail key

> [!TIP]
> If you use this library or contribute to it you should subscribe to the [lose95-keygen-rs-announce mailing list](https://lists.sr.ht/~velocifyer/lose95-keygen-rs-announce) to get important updates!

> [!TIP]
> Check out the [Mailing lists](https://sr.ht/~velocifyer/lose95-keygen-rs/lists)

## Usage as executable
Can be ran as a command with the syntax:
`lose95-keygen-rs {version} {command}`.
Version currently must be `0`.

The following commands are avalible.
  Retail (aka 0):  Outputs a retail key.  
  OEM (aka 1):     Outputs a OEM key.  
  ALL (aka 255):   Outputs a retail key and a OEM key.  
  Version (aka 2): Outputs the version.  
  HELP (aka 3):    Outputs this text.  
  
The behaviour with no arguments is undefined.

## Usage as library
Add
```toml
[dependencies]
lose95-keygen-rs = "1.1.1"
```
to your `Cargo.toml`.

Use `gen_retail(0)` to generate a retail key as a String.
Use `gen_oem(0)` to generate a OEM key as a String.
Use `gen_array(0, zeroed_digits_at_start)` to generates a array of 7 digits where the sum of the digits is divisible by 7 with`zeroed_digits_at_start` digits of the start of the array that are 0.

## Installation
  To install run `cargo install lose95-keygen-rs`.
  If that fails try `cargo install --locked lose95-keygen-rs`.
  If that fails make sure you have cargo installed by running `cargo --version` and that your rust version is ≥ `1.85.1` by running `rustc -Vv`.

## Issues and patches
  Bug reports and feature requests may be submited on [CodeFloe](https://codefloe.com/Velocifyer/lose95-keygen-rs/issues). Merge requests may be submitted on [CodeFloe](https://codefloe.com/Velocifyer/lose95-keygen-rs/pulls).
## Codeberg and Github
  This project is maintained on [CodeFloe](https://codefloe.com/Velocifyer/lose95-keygen-rs/). A mirror is available on [codeberg](https://codeberg.org/Velocifyer/lose95-keygen-rs), [github](https://github.com/Velocifyer/lose95-keygen-rs), and [sourcehut](https://sr.ht/~velocifyer/lose95-keygen-rs/).

## License and disclaimer
  This software and its documentation is dual licensed MIT/EXPAT or Apache-2.0. Some files may also accept other licenses.

  SPDX-License-Identifier: Apache-2.0 OR MIT

  SPDX-FileCopyrightText: Copyright 2025, 2026 𝕍𝕖𝕝𝕠𝕔𝕚𝕗𝕪𝕖𝕣

  Velocifyer is allowed to use this under the CC0 license.
  
  OBVIOUSLY THIS SOFTWARE DOES NOT HAVE A WARRANTY AND I AM NOT RESPONSIBLE FOR YOUR USE OF IT!

  Please see [the third party copyright notices](THIRD-PARTY.md).
  
  # IMPORTANT WARNING
  __lose95-keygen-rs and its documentation IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.__
