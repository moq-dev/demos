//! Command-line startup for the demo binaries, which all flatten moq-tokio's client config.

use std::ffi::{OsStr, OsString};

use moq_tokio::cli::{Answer, answer};
use usage_rs::{Command, Error, argv::spec::Spec};

/// Parse the process arguments, or print the reply to them and exit.
///
/// Takes the functions `usage_rs::Cli` derives, since they belong to no trait. Failures render
/// through [`moq_tokio::cli::answer`], so a rejected `--connect` URL is never echoed.
pub fn parse<T>(
	spec: &Spec<'_>,
	command: &Command<'_>,
	completion_request: impl FnOnce(&[OsString]) -> Option<String>,
	parse_from: impl for<'v> FnOnce(&[&'v OsStr]) -> Result<T, Error<'static, 'v>>,
) -> T {
	let args: Vec<OsString> = std::env::args_os().skip(1).collect();
	parse_args(&args, spec, command, completion_request, parse_from).unwrap_or_else(|answer| answer.exit())
}

/// [`parse`] on `args`, which exclude the program name, returning the reply instead of exiting.
fn parse_args<T>(
	args: &[OsString],
	spec: &Spec<'_>,
	command: &Command<'_>,
	completion_request: impl FnOnce(&[OsString]) -> Option<String>,
	parse_from: impl for<'v> FnOnce(&[&'v OsStr]) -> Result<T, Error<'static, 'v>>,
) -> Result<T, Answer> {
	if let Some(reply) = completion_request(args) {
		return Err(Answer::Question(reply));
	}
	let argv: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();
	parse_from(&argv).map_err(|err| answer(spec, command, &argv, err))
}

/// Refuse a config parsed from released spellings, naming what replaced each.
///
/// Call it before anything reads the config: those spellings land on hidden fields that nothing
/// honors, so continuing would dial with settings the command line never asked for.
pub fn check_deprecated(client: &moq_tokio::connect::Peer, quic: &moq_tokio::quic::Config) -> anyhow::Result<()> {
	let mut deprecated = client.deprecated();
	deprecated.extend(quic.deprecated());
	anyhow::ensure!(deprecated.is_empty(), "{deprecated}");
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[derive(usage_rs::Cli)]
	#[usage(unknown_flags = "error", args_override_self = false)]
	#[usage(name = "demo")]
	#[usage(completion, settings)]
	struct Config {
		/// Name of the demo.
		#[usage(long, default = "bay")]
		name: String,
		#[usage(flatten)]
		client: moq_tokio::connect::Peer,
		#[usage(flatten)]
		quic: moq_tokio::quic::Config,
	}

	fn run(args: &[&str]) -> Result<Config, Answer> {
		let args: Vec<OsString> = args.iter().map(OsString::from).collect();
		parse_args(
			&args,
			Config::spec(),
			Config::command(),
			Config::completion_request,
			Config::parse_from,
		)
	}

	fn config(args: &[&str]) -> Config {
		run(args).unwrap_or_else(|answer| panic!("{}", answer.message()))
	}

	fn reply(args: &[&str]) -> Answer {
		run(args).err().expect("should reply instead of parsing")
	}

	#[test]
	fn current_spellings_parse_and_pass() {
		let config = config(&["--name", "x", "--connect", "http://localhost:4443"]);
		assert_eq!(config.name, "x");
		assert_eq!(config.client.target.url.as_ref().unwrap().port(), Some(4443));
		check_deprecated(&config.client, &config.quic).unwrap();
	}

	#[test]
	fn help_is_a_question() {
		let answer = reply(&["--help"]);
		assert!(answer.is_question());
		assert!(answer.message().contains("Name of the demo."), "{}", answer.message());
	}

	#[test]
	fn completions_are_a_question() {
		let answer = reply(&["__complete_word__", "--shell", "bash", "--line", "demo --nam"]);
		assert!(answer.is_question());
		assert!(answer.message().contains("--name"), "{}", answer.message());
	}

	#[test]
	fn unknown_flags_fail() {
		let answer = reply(&["--nope"]);
		assert!(!answer.is_question());
		assert!(answer.message().contains("--nope"), "{}", answer.message());
	}

	#[test]
	fn rejected_urls_are_redacted() {
		let answer = reply(&["--connect", "secret-token"]);
		assert!(!answer.is_question());
		assert!(answer.message().contains("--connect"), "{}", answer.message());
		assert!(!answer.message().contains("secret-token"), "{}", answer.message());
	}

	#[test]
	fn released_spellings_are_refused() {
		for (flag, value, expected) in [
			(
				"--client-connect",
				"http://localhost:4443",
				"--client-connect / MOQ_CLIENT_CONNECT -> --connect / MOQ_CONNECT",
			),
			("--client-quic-max-streams", "8", "--client-quic-max-streams"),
		] {
			let config = config(&[flag, value]);
			let err = check_deprecated(&config.client, &config.quic).unwrap_err().to_string();
			assert!(err.contains(expected), "{err}");
		}
	}
}
