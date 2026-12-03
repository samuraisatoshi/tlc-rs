#!/bin/zsh
# Lotes de especificações sorteadas na régua da linha de comando (card CD-TLARS-007): para cada
# semente, gera especificações (gen_eval_specs.py), roda o jar como o oráculo roda (`oracle-run`,
# duas execuções por par), monta o manifesto e o censo da saída inteira (`cli-oracle`) e compara o
# binário `tlc-rs` como processo (`cli-check`, com o texto do jar à mão para reconhecer os pares
# pendentes do card 017). Apaga tudo o que deu igual; só o resumo vai para $SCRATCH/cli-batches.log,
# e os pares que divergem sem explicação ficam em $SCRATCH/cli-keep/<semente>.
#
# Uso: JAR=<tla2tools.jar> BINARY=<tlc-rs> SCRATCH=<pasta temporária> [COUNT=100] \
#        [XTASK=target/release/xtask] run_cli_batches.sh <semente>...
set -e
here=${0:A:h}
repo=${here:h:h}
cd $repo
: ${JAR:?"defina JAR com o caminho do tla2tools.jar pinado"}
: ${BINARY:?"defina BINARY com o caminho do tlc-rs"}
: ${SCRATCH:?"defina SCRATCH com uma pasta temporária"}
: ${XTASK:=target/release/xtask}
: ${COUNT:=100}
mkdir -p $SCRATCH/cli-keep
for seed in $@; do
  rm -rf $SCRATCH/cb $SCRATCH/cb-out $SCRATCH/cb-work $SCRATCH/cb-texts
  python3 -I xtask/generators/gen_eval_specs.py $SCRATCH/cb $COUNT $seed > /dev/null
  nice -n 10 $XTASK oracle-run --jar $JAR --corpus $SCRATCH/cb --out $SCRATCH/cb-out --run-id r \
    --repeat 2 --timeout-secs 30 > $SCRATCH/cb-oracle.log 2>&1 || true
  $XTASK cli-oracle --run $SCRATCH/cb-out/r --out $SCRATCH/cb --outputs $SCRATCH/cb-texts \
    > $SCRATCH/cb-census.log 2>&1
  nice -n 10 $XTASK cli-check --binary $BINARY --only corpus --corpus $SCRATCH/cb \
    --manifest $SCRATCH/cb/cli-corpus.tsv --census $SCRATCH/cb/cli-census.tsv \
    --work $SCRATCH/cb-work --expected $SCRATCH/cb-texts > $SCRATCH/cb-result.txt 2>&1 || true
  echo "semente $seed: $(sed -n 1p $SCRATCH/cb-census.log) | $(sed -n 1p $SCRATCH/cb-result.txt) | $(sed -n 2p $SCRATCH/cb-result.txt)" >> $SCRATCH/cli-batches.log
  mkdir -p $SCRATCH/cli-keep/$seed
  for name in $(grep '^[-!] ' $SCRATCH/cb-result.txt | sed 's/^[-!] \([A-Za-z0-9_\/]*\):.*/\1/'); do
    cp $SCRATCH/cb/$name.tla $SCRATCH/cb/$name.cfg $SCRATCH/cli-keep/$seed/ 2>/dev/null || true
  done
  grep '^Pendentes do card 017' $SCRATCH/cb-result.txt >> $SCRATCH/cli-batches.log || true
  grep '^[-!] ' $SCRATCH/cb-result.txt >> $SCRATCH/cli-batches.log || true
  rm -rf $SCRATCH/cb $SCRATCH/cb-out $SCRATCH/cb-work $SCRATCH/cb-texts
done
echo "fim" >> $SCRATCH/cli-batches.log
