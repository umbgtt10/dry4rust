// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::cli::cli_error::CliError;
use crate::cli::cli_error::CliResult;
use crate::cli::cli_overrides::CliOverrides;
use crate::cli::ports::Ports;
use crate::detection::analysis::Analysis;
use crate::detection::suppression::baseline_filter::BaselineFilter;
use crate::detection::suppression::ignore_file_reader::IgnoreFileReader;
use crate::input::config::Config;
use crate::input::config_reader::ConfigReader;
use crate::input::error::Error;
use crate::input::scanner::Scanner;
use crate::input::source_path::SourcePath;
use crate::parsing::units::analyzer::LanguageAnalyzer;

/// Everything one analysis run produces: the configuration it ran under and
/// what it found.
pub struct AnalysisOutput {
    config: Config,
    result: Analysis,
}

impl AnalysisOutput {
    #[must_use]
    pub const fn new(config: Config, result: Analysis) -> Self {
        Self { config, result }
    }

    fn from_config(
        analyzer: &dyn LanguageAnalyzer,
        ports: &Ports<'_>,
        config: Config,
    ) -> CliResult<Self> {
        let scanner = Scanner::new(config.root().clone())
            .with_excludes(config.exclude().to_vec())
            .with_extensions(
                analyzer
                    .file_extensions()
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            );
        let files: Vec<SourcePath> =
            ports
                .sources
                .source_files(&scanner)
                .map_err(|failure| Error::Read {
                    path: config.root().clone(),
                    reason: failure.to_string(),
                })?;

        if files.is_empty() {
            return Err(CliError::NoSourceFiles(config.root().clone()));
        }

        let ignore_file = IgnoreFileReader::new(ports.ignore).load(config.root())?;
        let baseline = BaselineFilter::load(ports.baseline, &config)?;
        let result = Analysis::analyze(
            analyzer,
            ports.sources,
            &files,
            &config,
            &ignore_file,
            &baseline,
        );

        Ok(Self { config, result })
    }

    /// Scan files, run the analysis pipeline, and return the output.
    ///
    /// Warnings are stored in [`AnalysisOutput::result`] but **not** printed;
    /// the caller is responsible for writing them to stderr.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::InvalidConfig`] when a configuration file is there
    /// and cannot be read, or states a value the tool cannot run under,
    /// [`CliError::NoSourceFiles`] when the scan finds nothing to analyse, and
    /// [`CliError::Analysis`] when the sources cannot be listed or the ignore
    /// file or the baseline cannot be read.
    pub fn produce(
        analyzer: &dyn LanguageAnalyzer,
        ports: &Ports<'_>,
        root: &SourcePath,
        overrides: &CliOverrides,
    ) -> CliResult<Self> {
        Self::from_config(analyzer, ports, Self::configure(ports, root, overrides)?)
    }

    /// The same run, with the baseline left out of it.
    ///
    /// What `baseline` records with: a recording that judged against the
    /// previous recording would hold only what had been added since, and the
    /// second run would empty the file.
    ///
    /// # Errors
    ///
    /// The same as [`AnalysisOutput::produce`], less the baseline.
    pub fn produce_ignoring_baseline(
        analyzer: &dyn LanguageAnalyzer,
        ports: &Ports<'_>,
        root: &SourcePath,
        overrides: &CliOverrides,
    ) -> CliResult<Self> {
        let config = Self::configure(ports, root, overrides)?;
        let named = config.baseline().cloned();
        let output = Self::from_config(analyzer, ports, config.with_baseline(None))?;
        Ok(Self {
            config: output.config.with_baseline(named),
            ..output
        })
    }

    #[must_use]
    pub const fn config(&self) -> &Config {
        &self.config
    }

    #[must_use]
    pub const fn result(&self) -> &Analysis {
        &self.result
    }

    fn configure(
        ports: &Ports<'_>,
        root: &SourcePath,
        overrides: &CliOverrides,
    ) -> CliResult<Config> {
        ConfigReader::new(ports.config)
            .load(root)
            .and_then(|config| overrides.apply_to(config))
            .map_err(|e| CliError::InvalidConfig(e.to_string()))
    }
}
