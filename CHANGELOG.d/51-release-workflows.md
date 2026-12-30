## Release workflows run to their end (unreleased)

`cpan.yml` installs `cpanm` and sets PERL5LIB and PATH in each job that calls it, and its tag check now compares the versions with the v on both sides. `maven.yml` installs Java 25 with `setup-java` in each job that uses Java. The workflows `release.yml`, `npm.yml`, `wheels.yml` and `nuget.yml` were read: no fault of these kinds was found. The new test `tests/workflow_programs.rs` checks the workflows.
