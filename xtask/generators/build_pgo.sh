#!/bin/zsh
# Compila o `tlc-rs` com otimização guiada por perfil (PGO, card CD-TLARS-025): um binário
# instrumentado roda as especificações de carga de `xtask/bench-fixtures` e as fixtures da linha de
# comando, o perfil se junta, e o binário final se compila com ele. O código-fonte é o mesmo e a
# saída é a mesma; só muda o que o compilador decide inlinar e como ele ordena o código. O ganho
# medido foi de 15 a 23% no tempo da busca sobre o binário de `cargo build --release`.
#
# O `cargo build --release` comum continua sendo suficiente e não depende deste script. O perfil
# só vale para a versão do compilador que o gerou: o `llvm-profdata` tem de ser o da mesma versão
# de LLVM do `rustc` (no macOS, `brew install llvm`).
#
# Uso: build_pgo.sh [<arquivo de saída do binário>]    (padrão: target/pgo/tlc-rs)
#      LLVM_PROFDATA=<caminho> PGO_WORK=<pasta de trabalho> build_pgo.sh
set -e
here=${0:A:h}
repo=${here:h:h}
cd $repo
out=${1:-$repo/target/pgo/tlc-rs}
work=${PGO_WORK:-$repo/target/pgo-work}

profdata=${LLVM_PROFDATA:-$(command -v llvm-profdata || true)}
if [ -z "$profdata" ] && [ -x /opt/homebrew/opt/llvm/bin/llvm-profdata ]; then
  profdata=/opt/homebrew/opt/llvm/bin/llvm-profdata
fi
# Linux/aarch64: o llvm-profdata vem no componente llvm-tools-preview do rustup.
if [ -z "$profdata" ]; then
  candidate=$(ls "$(rustc --print sysroot)"/lib/rustlib/*/bin/llvm-profdata 2>/dev/null | head -1)
  [ -n "$candidate" ] && profdata=$candidate
fi
if [ -z "$profdata" ]; then
  echo "erro: não achei o llvm-profdata; instale o LLVM (brew install llvm) ou defina LLVM_PROFDATA" >&2
  exit 1
fi
rust_llvm=$(rustc -vV | sed -n 's/^LLVM version: //p')
tool_llvm=$($profdata --version | sed -n 's/.*LLVM version //p' | head -1)
if [ "${rust_llvm%%.*}" != "${tool_llvm%%.*}" ]; then
  echo "erro: o rustc usa o LLVM $rust_llvm e o llvm-profdata é o do LLVM $tool_llvm; use o da mesma versão" >&2
  exit 1
fi

rm -rf $work
mkdir -p $work/raw $work/run

# 1. o binário instrumentado
RUSTFLAGS="-Cprofile-generate=$work/raw" \
  cargo build --release -p tla-cli --target-dir $work/gen
instrumented=$work/gen/release/tlc-rs

# 2. o treino: cada especificação de carga e as fixtures da linha de comando, em cópias
for spec in xtask/bench-fixtures/*.tla; do
  name=${spec:t:r}
  cp xtask/bench-fixtures/$name.tla xtask/bench-fixtures/$name.cfg $work/run/
  (cd $work/run && $instrumented -workers 1 -fp 0 -seed 1 -config $name.cfg $name.tla > /dev/null 2>&1) || true
done
for spec in xtask/cli-fixtures/*.tla; do
  name=${spec:t:r}
  cp xtask/cli-fixtures/$name.tla $work/run/
  [ -f xtask/cli-fixtures/$name.cfg ] && cp xtask/cli-fixtures/$name.cfg $work/run/
  (cd $work/run && $instrumented -workers 1 -fp 0 -seed 1 -config $name.cfg $name.tla > /dev/null 2>&1) || true
done

# 3. o perfil
$profdata merge -o $work/merged.profdata $work/raw

# 4. o binário final
RUSTFLAGS="-Cprofile-use=$work/merged.profdata" \
  cargo build --release -p tla-cli --target-dir $work/use
mkdir -p ${out:h}
cp $work/use/release/tlc-rs $out
echo "binário com PGO em $out"
