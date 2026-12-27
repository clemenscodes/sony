{
  cargo-llvm-cov,
  craneLib,
  host,
  jq,
  name,
  source,
  rustToolchain,
}:
let
  workspace = craneLib.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
  tools = "${rustToolchain}/lib/rustlib/${host}/bin";
  shared = {
    inherit (workspace) version;
    pname = "coverage-${name}";
    src = source;
    strictDeps = true;
    cargoExtraArgs = "--package ${name}";
  };
  cargoArtifacts = craneLib.buildDepsOnly (shared // { doCheck = false; });
in
craneLib.buildPackage (
  shared
  // {
    inherit cargoArtifacts;
    doCheck = true;
    nativeBuildInputs = [
      cargo-llvm-cov
      jq
    ];
    env = {
      LLVM_COV = "${tools}/llvm-cov";
      LLVM_PROFDATA = "${tools}/llvm-profdata";
    };
    preCheck = ''
      measure() {
        manifest=$(cargo metadata --no-deps --format-version 1 \
          | jq --raw-output --arg name '${name}' '.packages[] | select(.name == $name) | .manifest_path')
        directory=$(dirname "$manifest")

        targets='--bins'
        if [ -f "$directory/src/lib.rs" ]; then
          targets='--lib'
        fi

        code=0
        while IFS= read -r source_file; do
          case "$source_file" in
            */src/main.rs) continue ;;
          esac
          if grep --quiet '[^[:space:]]' "$source_file"; then
            code=1
          fi
        done < <(find "$directory/src" -name '*.rs')

        if [ "$code" = 0 ]; then
          echo "[COVERAGE] ${name} keeps no code of its own, so there is nothing for a test to read."
          return 0
        fi

        exceptions='src/main\.rs$'

        cargo llvm-cov clean --workspace
        cargo llvm-cov --package ${name} $targets \
          --ignore-filename-regex "$exceptions" \
          --json --output-path coverage.json

        jq --raw-output '
          .data[0].totals
          | "[COVERAGE] ${name} reads \(.regions.covered) of \(.regions.count) regions, \(.functions.covered) of \(.functions.count) functions, \(.lines.covered) of \(.lines.count) lines."
        ' coverage.json

        echo "[COVERAGE] code under #[cfg(test)] and under tests is the test itself, so it is not measured, as the coverage judge of the rust harness template does."
        : > test_code.txt
        while IFS= read -r source_file; do
          awk -v file="$(realpath "$source_file")" -v folder="$(dirname "$(realpath "$source_file")")" '
            /^[[:space:]]*#\[cfg\(test\)\]/ { pending = 1; next }
            pending && start == 0 && /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?mod[[:space:]]+[A-Za-z0-9_]+[[:space:]]*;/ {
              module = $0
              sub(/^.*mod[[:space:]]+/, "", module)
              sub(/[[:space:]]*;.*$/, "", module)
              print folder "/" module "/ 0 0"
              pending = 0
              next
            }
            pending && start == 0 && /\{/ { start = NR; depth = 0 }
            start {
              opening = gsub(/\{/, "{")
              closing = gsub(/\}/, "}")
              depth += opening - closing
              if (depth <= 0) { print file " " start " " NR; start = 0 }
            }
            !/^[[:space:]]*#\[/ { pending = 0 }
          ' "$source_file" >> test_code.txt
        done < <(find "$directory/src" -name '*.rs')
        if [ -d "$directory/tests" ]; then
          echo "$(realpath "$directory/tests")/ 0 0" >> test_code.txt
        fi

        jq --raw-output '
          .data[0].files[]
          | .filename as $file
          | .segments[]
          | select(.[2] == 0 and .[4] == true)
          | "\($file) \(.[0]) \(.[1])"
        ' coverage.json > unreached.txt

        awk '
          NR == FNR { test_file[NR] = $1; test_start[NR] = $2; test_end[NR] = $3; count = NR; next }
          {
            inside = 0
            for (index_of_range = 1; index_of_range <= count; index_of_range++) {
              range_file = test_file[index_of_range]
              if (substr(range_file, length(range_file)) == "/") {
                if (index($1, range_file) == 1) { inside = 1 }
              } else if ($1 == range_file && $2 >= test_start[index_of_range] && $2 <= test_end[index_of_range]) {
                inside = 1
              }
            }
            if (!inside) { print "[COVERAGE] " $1 ":" $2 ":" $3 " is a region no test reaches" }
          }
        ' test_code.txt unreached.txt > gaps.txt

        if [ -s gaps.txt ]; then
          echo "[COVERAGE] a line no test reaches is a claim nothing proves."
          cat gaps.txt
          exit 1
        fi

        echo "[COVERAGE] ${name} is read through, every region, every function, every line."
      }
    '';
    cargoTestCommand = "measure";
  }
)
