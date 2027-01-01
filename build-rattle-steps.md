# Run the book code with Rattle: a reader's guide

For readers of *Proven Code: Formal Verification with Rattle* and *[Rattle by Example](https://opendomain.github.io/rattle-by-example/)*. It takes you from nothing to testing both books' code on a rented Linux server, then building Rattle yourself.

**Short on time or money?** To only try the book code, do Steps 1 to 13 and then Step 18. That skips the 4 to 6 hour build and the second test round.

**Words used here:** *published compiler* is one that someone else already built. *Your fork* is your own copy of Rattle on GitHub.

Written 31 December 2026. Rattle commit: `3237c1496bb7566637d2bacf51c67d8c984d4e56` (the head of `main` that day).

**The order:**

1. Start with a compiler that is already published (Step 10).
2. Test everything: Rattle, both books, and Rust to Rattle (Steps 11 to 14).
3. Then rebuild Rattle from your fork (Step 15).
4. Run all the same tests again and compare (Step 16).

**What has been tried.** The Rust checks (Step 7 test repo, both books' Rust code, the converted bubble sort) were run while preparing this guide. **Nothing on a rented VM, and nothing involving the Rattle compiler, has been run, and the download in Step 10 has not been fetched or opened.** Treat those commands as a first draft and stop at the first failure.

**Where you type:** `[PC]` is your own computer, `[VM]` is the rented server, `[WEB]` is a browser.

## 0. Before you start

- You need x86-64 Linux with AVX2, **32 GB of memory and 100 GB of disk**. The rebuild and the full tests need that much.
- Time: the rebuild takes 4 to 6 hours and Rattle's full tests about 2.25 hours per round, on 12 cores. There are two rounds. A 16 vCPU VM is often 8 physical cores, so expect longer.
- Budget: roughly 12 to 18 VM hours, about $8 to $11 at $0.61 an hour before tax. This is an estimate, not a measurement.
- You need: a payment card, an email address, and a free [GitHub account](https://github.com/signup). Where this guide says `YOUR_NAME`, use your GitHub user name.
- You should be comfortable typing commands into a terminal. No Rattle experience is needed.
- **The server costs money until you delete it.** Do not leave this half finished without doing Step 18.
- Already have 64-bit Linux, or Windows with WSL2, with AVX2 and enough memory? You may be able to skip Steps 1 to 5 (not tried). Use an account or machine without anything private on it.
- **The VM is disposable. Put no passwords or GitHub tokens on it.** It will run a third-party program and unverified tests.

## 1. Choose a host

Any x86-64 Linux server that meets Step 0 will do. These five were compared (AWS was not). Prices are US dollars per hour, on demand, from vendor and third-party pages read on 31 December 2026. Check the price on the order screen. The uptime figures are promises in each vendor's service agreement, not measured uptime.

| Host and plan | vCPU / RAM | About $/h | Uptime promise | Pros | Cons |
|---|---|---|---|---|---|
| **Vultr** Optimized, General Purpose | 16 / 64 GB, dedicated | 0.61 (0.48 with block storage) | 100% | Big NVMe disk, simple console, hourly | Credits are the only remedy; stopped VMs still bill |
| **Akamai (Linode)** Dedicated 32 GB | 16 / 32 GB, dedicated | 0.43 | 99.99% | Cheapest dedicated option here with 640 GB disk, good docs | RAM is exactly the minimum; larger plans can need a support ticket |
| **DigitalOcean** General Purpose | 16 / 64 GB, dedicated | 0.75 | 99.99% | Easiest to use, per-second billing | Priciest; new accounts often cannot create large sizes |
| **Google Cloud** n2d-standard-16 | 16 / 64 GB | 0.68 plus disk | 99.9% (published page; check the SLA) | Very reliable platform, stopping ends compute charges | Hardest to set up; the free trial is capped at 8 cores, so it cannot run this |
| **Hetzner** CCX43 | 16 / 64 GB, dedicated | 0.52 (US) | 99.9% | Good value in Europe and the US | New accounts start with 8 dedicated vCPUs and can ask for more only after a month |

Budget alternative: Hetzner CX53 (16 shared vCPU, 32 GB, about €0.05/h, Europe). Shared cores, minimum memory, and Hetzner restricted new server creation for part of 2026.

**Choice: Vultr, 16 vCPU / 64 GB.** It has memory to spare, enough disk, and hourly billing. No published waiting period for large plans turned up, but a new account may still have limits. If Vultr refuses the size, use the Linode plan.

## 2. Sign up for the shortest term `[WEB]`

Hourly billing has no contract. You pay while the server **exists**.

1. Make an SSH key first. `[PC]` (PowerShell, macOS or Linux):
   ```sh
   ssh-keygen -t ed25519 -f ~/.ssh/rattle_vm
   ```
   In PowerShell, if `~` is not accepted, use `$HOME\.ssh\rattle_vm`.
2. Go to <https://www.vultr.com/>, create an account, verify your email, and add a payment method. A deposit or card check may be asked for.
3. Turn on two-factor authentication.
4. Under **Account, SSH Keys**, add the contents of `rattle_vm.pub`.
5. Set a billing alert if offered.

## 3. Get the VM running

`[WEB]` Deploy a new server:

- Type: Optimized Cloud Compute, General Purpose
- Size: 16 vCPU, 64 GB
- Location: the one nearest to you
- Image: **Ubuntu 24.04 LTS x64**
- SSH key: `rattle_vm`
- Backups: off (they cost extra)

Add a firewall group that allows inbound TCP 22 from your own IP address only.

`[PC]`
```sh
ssh -i ~/.ssh/rattle_vm root@YOUR_VM_IP
```

`[VM]` as root, make an ordinary user. Do the rest as that user.
```sh
adduser --disabled-password --gecos "" builder
usermod -aG sudo builder
echo 'builder ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/builder
install -d -m 700 -o builder -g builder /home/builder/.ssh
install -m 600 -o builder -g builder /root/.ssh/authorized_keys /home/builder/.ssh/
```
Log out and back in as `builder`.

## 4. Update the VM `[VM]`

```sh
sudo apt-get update && sudo apt-get -y full-upgrade && sudo reboot
```
Reconnect after a minute. Then check the machine:
```sh
uname -m                                  # x86_64
grep -q avx2 /proc/cpuinfo && echo AVX2 ok
nproc; free -g; df -h /
```
Stop here if any of these fall short.

## 5. Add swap and a session that survives disconnects `[VM]`

```sh
sudo fallocate -l 16G /swapfile && sudo chmod 600 /swapfile
sudo mkswap /swapfile && sudo swapon /swapfile
sudo apt-get install -y tmux
tmux new -s rattle          # after a disconnect:  tmux attach -t rattle
```

## 6. Install what Rust needs `[VM]`

```sh
sudo apt-get install -y build-essential git curl ca-certificates python3 pkg-config unzip zip
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
rustc --version && cargo --version
mkdir -p ~/work ~/out
```

## 7. Test the Rust install `[VM]`

Test repository: [oyvindln/adler2](https://github.com/oyvindln/adler2), a small checksum library with no required dependencies.

```sh
cd ~/work
git clone https://github.com/oyvindln/adler2.git
cd adler2 && git checkout 89a031a
cargo test 2>&1 | tee ~/out/rust-adler2.log
```
Expected: all tests pass (6, then 4). Optional heavier test: clone `BurntSushi/ripgrep` and run `cargo test`.

## 8. Fork Rattle `[WEB]`

Open <https://github.com/anthropics/rattle>, press **Fork**, choose your own account, create. A fork of a public repository is public.

Then, `[VM]`, save your GitHub user name so later commands can use it:
```sh
echo 'export GH_USER=YOUR_NAME' >> ~/.bashrc    # replace YOUR_NAME first
. ~/.bashrc
echo "$GH_USER"
```

## 9. Install what Rattle needs `[VM]`

```sh
cd ~
curl -fsSL -o bazel https://github.com/bazelbuild/bazelisk/releases/download/v1.31.0/bazelisk-linux-amd64
echo "37c6c243a5a0d2cb6a16a74012c108c47ae9eb5c0455251881e66e7f393a4ce1  bazel" | sha256sum -c - \
  && sudo install -m 755 bazel /usr/local/bin/bazel
```
Do not continue unless it printed `bazel: OK`.

Ubuntu 24.04 can block the sandbox Bazel uses. On this throwaway VM only:
```sh
sudo sysctl kernel.apparmor_restrict_unprivileged_userns=0
```

## 10. Get the published compiler (no build) `[VM]`

Anthropic publishes source only. Several other people publish builds of this commit. This guide uses [rattle-school/rattle-toolchain](https://github.com/rattle-school/rattle-toolchain/releases/tag/3237c14-1), **unofficial**, a 109 MB download. You take only the compiler from it; all source comes from your fork.

**Why trust the file at all:** its compiler has the SHA-256 `f33002fb…47e0`. People who built the same commit themselves [report the same hash](https://github.com/anthropics/rattle/issues/13). A match shows the file is that build. It does not show Rattle is correct, and the reports are those people's own.

Your fork's source first:
```sh
cd ~/work
git clone "https://github.com/${GH_USER:?do Step 8 first}/rattle.git"
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
```
Then the compiler, checked twice:
```sh
mkdir -p ~/download && cd ~/download
curl -fLO https://github.com/rattle-school/rattle-toolchain/releases/download/3237c14-1/rattle-3237c14-linux-x86_64.tar.gz
echo "f7617c3ebba78de26fa8404bbdf28a98fce983dd30350ae16591f0786d5bc47f  rattle-3237c14-linux-x86_64.tar.gz" | sha256sum -c - \
  && tar -xzf rattle-3237c14-linux-x86_64.tar.gz \
       rattle-3237c14-linux-x86_64/rattle/build/rattle rattle-3237c14-linux-x86_64/rattle/build/notices
echo "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0  rattle-3237c14-linux-x86_64/rattle/build/rattle" | sha256sum -c - \
  && mkdir -p ~/work/rattle/rattle/build \
  && cp -r rattle-3237c14-linux-x86_64/rattle/build/. ~/work/rattle/rattle/build/
git -C ~/work/rattle rev-parse HEAD > ~/work/rattle/rattle/build/commit
```
**Both checks must print `OK`. If either fails, stop and delete the download.**

Rattle's own `BUILD.bazel` accepts a downloaded `build/rattle`, so Bazel will use this one. It still compiles the proof assistant (AnTT) and checks the libraries on first use.

```sh
{ git -C ~/work/rattle rev-parse HEAD 'HEAD^{tree}'; sha256sum ~/work/rattle/rattle/build/rattle;
  bazel --version; gcc --version | head -1; uname -r; } | tee ~/out/versions.txt
```

**If that release is gone:** [mikamika06/rattleup](https://github.com/mikamika06/rattleup/releases) and [rattle-tools/rattle-toolchain](https://github.com/rattle-tools/rattle-toolchain) also publish builds. Accept a compiler only if its SHA-256 is the `f33002…` value above.

## 11. Get all the code to be tested `[VM]`

**The two books' code** (both public):
```sh
cd ~/work
git clone https://github.com/opendomain/rattle-book-code.git
git clone https://github.com/opendomain/rattle-by-example-code.git
ln -sfn ~/work/rattle rattle-book-code/printshop/rattle
```
Both books expect Rattle beside them as `../rattle`, which this layout and the link give.

**Do not run the print shop's `scripts/setup.sh`.** It can delete your compiler and build a new one.

**Rust to Rattle.** Can Rust that was converted from another language go on to Rattle? No converter tool exists for this yet, so try the first step by hand on two examples:

| Example | Converted from | By |
|---|---|---|
| [`bubble_sort.rs`](https://github.com/py2many/py2many/blob/main/tests/expected/bubble_sort.rs) | Python | py2many |
| [dtolnay/unsafe-libyaml](https://github.com/dtolnay/unsafe-libyaml) | C | c2rust |

```sh
cd ~/work
git clone https://github.com/dtolnay/unsafe-libyaml.git
mkdir -p rattle/rattle/ports/bubble/src && cd rattle/rattle/ports/bubble
cat > BUILD.bazel <<'EOF'
load("//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "bubble",
    deps = ["//library/std"],
    proved = False,
)
EOF
cat > src/main.rs <<'EOF'
pub fn bubble_sort(seq: &mut Vec<i32>) -> Vec<i32> {
    let len = seq.len();
    for _ in 0..len {
        for n in 1..len {
            if seq[n] < seq[n - 1] {
                let t = seq[n];
                seq[n] = seq[n - 1];
                seq[n - 1] = t;
            }
        }
    }
    seq.to_vec()
}

fn main() {
    let mut unsorted = vec![14, 11, 19, 5, 16, 10, 19, 12, 5, 12];
    let out = bubble_sort(&mut unsorted);
    for x in &out {
        println!("{}", x);
    }
}
EOF
```
This is the py2many sort, tidied by hand to remove its `anyhow` dependency and casts. The C example is only checked as Rust for now: porting it to Rattle is a project of its own.

## 12. Make one script that runs every test `[VM]`

Using one script means both rounds test exactly the same things.

```sh
cat > ~/work/run-all-tests.sh <<'EOF'
#!/bin/bash
# Usage: bash run-all-tests.sh NAME     results go to ~/out/NAME
set -u -o pipefail
[ $# -eq 1 ] || { echo "give a name for this round"; exit 2; }
W=$HOME/work; O=$HOME/out/$1
mkdir -p "$O/logs"; : > "$O/summary.txt"

run() {   # name, folder, command
    local name=$1 dir=$2; shift 2
    if (cd "$dir" && "$@") >"$O/logs/$name.log" 2>&1; then r=PASS; else r=FAIL; fi
    echo "$r $name" | tee -a "$O/summary.txt"
}

sha256sum "$W/rattle/rattle/build/rattle" | tee "$O/compiler.sha256"

# Start clean, so nothing is left from another compiler
for d in "$W/rattle/rattle" "$W/rattle-book-code" "$W/rattle-by-example-code" \
         "$W/rattle-book-code/printshop/rattle-app"; do
    (cd "$d" && bazel clean --expunge) >/dev/null 2>&1
done

R=$W/rattle/rattle
run rattle-hello        "$R" bash -c 'echo hello | bazel run //tests/programs/cat'
run rattle-all-tests    "$R" bazel test --define checked=off //...
run rattle-compiler     "$R" bazel test //compiler:proved //compiler:verdicts

# Each of these checks the expected failures too: a broken example passes only if it
# fails with the message the book names, and any other failure is a FAIL.
run book-rust           "$W/rattle-book-code" python3 tools/check_all.py
run book-rattle         "$W/rattle-book-code" python3 tools/verify.py --any-compiler
run rbe-rust-rattle     "$W/rattle-by-example-code" python3 tools/check_all.py --rattle
run printshop-script    "$W/rattle-book-code/printshop/rattle-app" sh scripts/check.sh

run r2r-bubble-rust     "$R/ports/bubble" bash -c 'rustc --edition 2024 -o /tmp/bubble src/main.rs && /tmp/bubble'
run r2r-bubble-rattle   "$R" bash -c 'bazel build //ports/bubble && diff <(./bazel-bin/ports/bubble/bubble) <(/tmp/bubble)'
run r2r-libyaml-rust    "$W/unsafe-libyaml" cargo build --lib

# One line per Bazel test, so two rounds can be compared
grep -hE '^//[^ ]+ .*(PASSED|FAILED|TIMEOUT|FLAKY|NO STATUS)' "$O"/logs/rattle-*.log |
    awk '{ for (i = 2; i <= NF; i++) if ($i ~ /^(PASSED|FAILED|TIMEOUT|FLAKY|NO)$/) { print $1, $i; break } }' |
    sort > "$O/bazel-tests.txt"
echo "done: $(grep -c ^PASS "$O/summary.txt") passed, $(grep -c ^FAIL "$O/summary.txt") failed"
! grep -q ^FAIL "$O/summary.txt"    # exit with an error if anything failed
EOF
```

## 13. Round 1: test everything with the published compiler `[VM]`

```sh
bash ~/work/run-all-tests.sh published
cat ~/out/published/summary.txt
```
It takes several hours. Stay in `tmux`.

**Expect failures.** None of the book code has ever been compiled. A `FAIL` is a result to read, not a reason to stop. The logs are in `~/out/published/logs/`.

- Some examples are meant to fail: those with `broken` in the name, and `examples/ch04/hole`. The checks count them as passing only when they fail with the expected message, so every `FAIL` line is unexpected.
- `book-rattle` covers the print shop, its checkpoints, its tests, the optimized build and the proof controls. Its log ends with a PASS or FAIL line for each one.
- If every book package fails on a missing nightly Rust feature, add this line to that repository's `.bazelrc` and run the script again:
  ```
  build --@rules_rust//rust/toolchain/channel=nightly
  ```
- The print shop has proofs on and only one written by hand, so unproved goals are expected. To find compile errors first, set `proved = False` in `printshop/BUILD.bazel`, then set it back.

**Experiment now**, if you want to: change the examples or fix a failure, and run the script again. Keep a copy of your changes; the server will be deleted.

**Found a problem in a book's code?** Please report it on [rattle-book-code](https://github.com/opendomain/rattle-book-code/issues) or [rattle-by-example-code](https://github.com/opendomain/rattle-by-example-code/issues). Include the example's folder, the log file, and the hash from `compiler.sha256`. Read the log first and remove anything private.

## 14. Compare with the Rattle repository `[VM]`

Anthropic publishes no binary, so compare your source with upstream, and your compiler with the independently reported hash.

```sh
cd ~/work
git clone https://github.com/anthropics/rattle.git rattle-upstream
git -C rattle-upstream checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
diff <(git -C rattle-upstream rev-parse 'HEAD^{tree}') <(git -C rattle rev-parse 'HEAD^{tree}') && echo "source identical"
git -C rattle status --short          # expect only rattle/ports/
cat ~/out/published/compiler.sha256   # f33002fb...47e0
```

## 15. Now rebuild Rattle from your fork `[VM]`

Do this after Round 1 is finished. It needs 32 GB of memory and 4 to 6 hours on 12 cores.

`bootstrap.sh` deletes the downloaded compiler and starts from source, so keep a copy first:
```sh
cp ~/work/rattle/rattle/build/rattle ~/out/published/rattle.bin

cd ~/work/rattle/antt && rustup target add x86_64-unknown-linux-musl
cd ../rattle
set -o pipefail
time ./bootstrap.sh 2>&1 | tee ~/out/build-own.log     # can be silent for an hour
git -C .. rev-parse HEAD > build/commit
sha256sum build/rattle
```
Success ends with a line saying stages 4 and 5 are equal. If the build fails, put the copy back:
`cp ~/out/published/rattle.bin ~/work/rattle/rattle/build/rattle`

## 16. Round 2: run all the tests again with your own compiler `[VM]`

```sh
bash ~/work/run-all-tests.sh own
cd ~/out
diff published/compiler.sha256 own/compiler.sha256 && echo "SAME COMPILER"
diff published/summary.txt own/summary.txt && echo "SAME RESULTS"
diff published/bazel-tests.txt own/bazel-tests.txt && echo "SAME RATTLE TESTS"
```

| What you see | What it means |
|---|---|
| All three say SAME | Your build matches the published one and behaves the same |
| Different hash, same results | Record it. A different folder path or machine is one possible cause |
| Different results | Read both logs. Run that one test again: it may be a timeout or flaky |

If you changed book code between the rounds, run Round 1 again first (copy `rattle.bin` back), or the two are not comparable.

## 17. Optional: publish your build and results

`[VM]`
```sh
cp ~/work/rattle/rattle/build/rattle ~/work/rattle/LICENSE ~/work/rattle/NOTICE ~/out/own/
cd ~ && tar --exclude=rattle.bin -czf rattle-3237c14-results.tar.gz out
sha256sum rattle-3237c14-results.tar.gz
```
`[PC]`
```sh
scp -i ~/.ssh/rattle_vm builder@YOUR_VM_IP:rattle-3237c14-results.tar.gz .
```
**Look before you publish:** the summaries, the hashes and the logs (they contain user names and paths). The fork is public, so the upload will be too. Attach it to a release; do not commit the binary into Git.

Publishing is your choice and nothing later depends on it. `[PC]`, with the [GitHub CLI](https://cli.github.com/) signed in:
```sh
gh release create build-3237c14 rattle-3237c14-results.tar.gz \
  --repo YOUR_NAME/rattle --target 3237c1496bb7566637d2bacf51c67d8c984d4e56 \
  --title "Unofficial build of Rattle 3237c14 with test results" \
  --notes "Built from source, not audited, not from Anthropic. Test logs inside."
```

## 18. Finish and stop paying

1. `[PC]` Copy everything: `scp -r -i ~/.ssh/rattle_vm builder@YOUR_VM_IP:out ./rattle-results`
2. `[PC]` Copy any changes you made to the examples, then check the files open.
3. `[WEB]` **Destroy** the server. Powering it off does not stop the charges.
4. Delete any snapshots, extra disks and reserved IP addresses.
5. Check the billing page the next day.

If you pause overnight, you keep paying (about $15 a day at $0.61).

## If something fails

| Symptom | Try |
|---|---|
| Build killed, or "signal 9" | Out of memory: check `free -g`, add swap, use a 64 GB plan |
| "No space left" | `df -h`; `bazel clean` |
| Step 10 hash does not match | Do not run the file. Try another publisher, or go to Step 15 and build |
| Sandbox or "Operation not permitted" errors | The `sysctl` line in Step 9 (it resets on reboot) |
| Disconnected | `tmux attach -t rattle` |
| `git clone` of your fork asks for a password | `GH_USER` is wrong or the fork is missing: repeat Step 8. Do not type a password on the server |
| Anything in Rattle | Keep the log. Rattle is a research preview and is not maintained |

## Sources

- Rattle: <https://github.com/anthropics/rattle> (README, `bootstrap.sh`, `BUILD.bazel`, issue 13)
- Prebuilt compiler: <https://github.com/rattle-school/rattle-toolchain> (release `3237c14-1`)
- Vultr billing: <https://docs.vultr.com/support/platform/billing/are-stopped-instances-still-billed-on-vultr>
- Linode pricing: <https://www.akamai.com/cloud/pricing/cpu>
- DigitalOcean pricing: <https://www.digitalocean.com/pricing/droplets>
- Google trial terms: <https://cloud.google.com/terms/free-trial>
- Hetzner: <https://www.hetzner.com/cloud/general-purpose/>, <https://docs.hetzner.com/cloud/servers/faq/>
