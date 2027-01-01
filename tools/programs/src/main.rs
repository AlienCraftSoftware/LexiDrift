//! Types in a real program through the installed LexiDrift keyboard, checks the text and films it.
//!
//! | Command | What |
//! |---|---|
//! | `lexidrift-programs` | The whole test. Takes over the keyboard for about half a minute |
//! | `lexidrift-programs --check` | Presses no keys: opens Notepad, reads its text, films only its window |
//!
//! The same words are typed twice: first with the plain keyboard, where the mistake must stay, then with LexiDrift.
//! Otherwise a program that corrects by itself could take the credit.

#[cfg(windows)]
mod film;
#[cfg(windows)]
mod keyboard;
#[cfg(windows)]
mod keys;
#[cfg(windows)]
mod notepad;
#[cfg(windows)]
mod run;

fn main() -> std::process::ExitCode {
    #[cfg(windows)]
    return run::main();
    #[cfg(not(windows))]
    {
        eprintln!("This test is only for Windows so far.");
        std::process::ExitCode::FAILURE
    }
}
