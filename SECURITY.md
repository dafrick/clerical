# Security

## Reporting a vulnerability

Please report vulnerabilities privately, through GitHub's private vulnerability reporting: open the repo's **Security**
tab and choose **Report a vulnerability**. Do not open a public issue, pull request or discussion about it.

Say which version is affected, how to reproduce it, and what an attacker could do with it. We will confirm we got your
report, keep you updated while we work on a fix, and credit you when the fix is released, unless you ask us not to.

Only the latest release gets security fixes.

## What clerical does to your machine

clerical runs the command you give it, with the arguments the config lists, and the config's teardown. So a config is as
trusted as a script: do not run clerical with one you have not read. It runs no shell, uses no network and writes no
files of its own; what the checked command does is up to that command. Reports about these are especially welcome:

- clerical running something the config and command line do not name;
- clerical stopping a process that is not from one of its runs;
- output of the checked command, or a config, that makes clerical do anything but report.
