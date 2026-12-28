//! Compile the current derive through the oldest runtime that can select it.

#[cfg(test)]
mod tests {
  use std::fs;
  use std::io;
  use std::num::ParseIntError;
  use std::path::Path;
  use std::process::Command;
  use std::process::Output;

  use strict_test_support::PredicateFailure;
  use strict_test_support::TempDir;
  use strict_test_support::TestFailure;
  use strict_test_support::ensure_that;

  /// First runtime with the stable helpers. Keep this fixed throughout the minor line.
  const FIRST_RUNTIME: &str = "2.1.2";

  /// Preserve the complete command and its native output on a consumer failure.
  #[derive(Debug, thiserror::Error)]
  enum ConsumerError {
    /// The test directory could not be prepared.
    #[error(transparent)]
    Fixture(#[from] TestFailure),
    /// The fixture could not be materialized or Cargo could not run.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// A Cargo version component could not be read as an integer.
    #[error(transparent)]
    Version(#[from] ParseIntError),
    /// There is no representable successor to this version component.
    #[error("cannot advance version component {0}")]
    Overflow(u64),
    /// Cargo rejected the requested pair or the consumer failed.
    #[error(transparent)]
    Cargo(#[from] Box<PredicateFailure<(Command, Output)>>),
  }

  /// Keep this consumer outside the producer's workspace and its source overrides.
  #[test]
  fn candidate_derive_works_with_oldest_admitting_runtime() -> Result<(), ConsumerError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let project = TempDir::new("thiserror-downstream")?;
    let fixture = root.join("tests/compatibility");
    let _manifest_size = fs::copy(fixture.join("Cargo.toml.in"), project.child("Cargo.toml"))?;
    let _consumer_size = fs::copy(fixture.join("consumer.rs"), project.child("consumer.rs"))?;
    let candidate = env!("CARGO_PKG_VERSION");
    let first = candidate == FIRST_RUNTIME;
    // Before the first publication there is no previous runtime to download.
    // Later patches must actually compile against that released runtime.
    let (package, path) = if first {
      ("thiserror", root.to_owned())
    } else {
      ("thiserror-impl", root.join("impl"))
    };
    let selection = format!("patch.cargo-strict.{package}.path={path:?}");
    let cargo = |args: &[&str], expected_path: Option<bool>| -> Result<(), ConsumerError> {
      let mut request = Command::new(env!("CARGO"));
      let configured = request.current_dir(project.path()).args(["--config", &selection]).args(args);
      let output = configured.output()?;
      ensure_that((request, output), "Cargo resolves and exercises the required pair", |observed| {
        observed.1.status.success() && expected_path.is_none_or(|local| observed.1.stdout.starts_with(b"path+") == local)
      })
      .map(drop)
      .map_err(Box::new)
      .map_err(Into::into)
    };
    if !first {
      cargo(&["update", "-p", "thiserror", "--precise", FIRST_RUNTIME], None)?;
    }
    cargo(&["run", "--no-default-features"], None)?;
    cargo(&["pkgid", "-p", &format!("thiserror@{FIRST_RUNTIME}")], Some(first))?;
    cargo(&["pkgid", "-p", &format!("thiserror-impl@{candidate}")], Some(true))?;
    cargo(&["run", "--features", "std"], None)
  }

  /// Ask Cargo to resolve the unmodified runtime manifest with controlled path
  /// versions. This checks the requirement independently of registry availability.
  #[test]
  fn runtime_admits_derive_patches_only_in_its_minor_line() -> Result<(), ConsumerError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let project = TempDir::new("thiserror-requirement")?;
    let runtime = project.child("runtime");
    fs::create_dir_all(runtime.join("src"))?;
    fs::create_dir_all(runtime.join("impl/src"))?;
    // Only Cargo's resolver runs here. The independent consumer above exercises rustc.
    for file in ["Cargo.toml", "src/lib.rs", "impl/src/lib.rs"] {
      let _size = fs::copy(root.join(file), runtime.join(file))?;
    }
    fs::write(
      project.child("Cargo.toml"),
      "[package]\nname = 'caller'\nversion = '0.0.0'\nedition = '2024'\npublish = false\n[workspace]\nexclude = ['runtime']\n[lib]\npath \
       = 'consumer.rs'\n[dependencies]\nthiserror = { path = 'runtime' }\n",
    )?;
    let _size = fs::copy(root.join("tests/compatibility/consumer.rs"), project.child("consumer.rs"))?;
    let major = env!("CARGO_PKG_VERSION_MAJOR");
    let minor = env!("CARGO_PKG_VERSION_MINOR").parse::<u64>()?;
    let patch = env!("CARGO_PKG_VERSION_PATCH").parse::<u64>()?;
    let successor = |value: u64| value.checked_add(1).ok_or(ConsumerError::Overflow(value));
    let next_patch = format!("{major}.{minor}.{}", successor(patch)?);
    let next_minor = format!("{major}.{}.0", successor(minor)?);
    for version in [env!("CARGO_PKG_VERSION"), next_patch.as_str(), next_minor.as_str()] {
      let manifest =
        format!("[package]\nname = 'thiserror-impl'\nversion = '{version}'\nedition = '2024'\npublish = false\n[lib]\nproc-macro = true\n");
      fs::write(runtime.join("impl/Cargo.toml"), manifest)?;
      let mut request = Command::new(env!("CARGO"));
      let output = request
        .current_dir(project.path())
        .args(["tree", "--edges", "normal"])
        .output()?;
      let matches_requirement = if version == next_minor {
        let diagnostic = String::from_utf8_lossy(&output.stderr);
        output.status.code() == Some(101) && diagnostic.contains("thiserror-impl") && diagnostic.contains(version)
      } else {
        output.status.success()
      };
      ensure_that((request, output), "Cargo permits patch updates and rejects the next minor", |_| {
        matches_requirement
      })
      .map(drop)
      .map_err(Box::new)?;
    }
    Ok(())
  }
}
