#!/bin/zsh
# Lotes de especificações sorteadas na régua da busca (card CD-TLARS-006): para cada semente, gera
# especificações (gen_eval_specs.py), roda o jar como o ASB (`oracle-run`, duas execuções por
# par), monta o manifesto e o censo (`check-oracle`) e compara o verificador novo (`check-check`).
# Apaga tudo o que deu igual; só os pares que divergem ficam em $SCRATCH/check-keep, e o resumo vai
# para $SCRATCH/check-batches.log.
#
# Uso: JAR=<tla2tools.jar> SCRATCH=<pasta temporária> [COUNT=100] [XTASK=target/release/xtask] \
#        run_check_batches.sh <semente>...
set -e
here=${0:A:h}
repo=${here:h:h}
cd $repo
: ${JAR:?"defina JAR com o caminho do tla2tools.jar pinado"}
: ${SCRATCH:?"defina SCRATCH com uma pasta temporária"}
: ${XTASK:=target/release/xtask}
: ${COUNT:=100}
mkdir -p $SCRATCH/check-keep
for seed in $@; do
  rm -rf $SCRATCH/cb $SCRATCH/cb-out
  python3 -I xtask/generators/gen_eval_specs.py $SCRATCH/cb $COUNT $seed > /dev/null
  nice -n 10 $XTASK oracle-run --jar $JAR --corpus $SCRATCH/cb --out $SCRATCH/cb-out --run-id r \
    --repeat 2 --timeout-secs 30 > $SCRATCH/cb-oracle.log 2>&1 || true
  $XTASK check-oracle --run $SCRATCH/cb-out/r --out $SCRATCH/cb > $SCRATCH/cb-census.log 2>&1
  nice -n 10 $XTASK check-check --corpus $SCRATCH/cb --manifest $SCRATCH/cb/check-corpus.tsv \
    > $SCRATCH/cb-result.txt 2>&1 || true
  echo "semente $seed: $(sed -n 1p $SCRATCH/cb-census.log) | $(sed -n 3p $SCRATCH/cb-result.txt)" >> $SCRATCH/check-batches.log
  for name in $(grep '^- ' $SCRATCH/cb-result.txt | sed 's/^- \([A-Za-z0-9_\/]*\):.*/\1/'); do
    cp $SCRATCH/cb/$name.tla $SCRATCH/cb/$name.cfg $SCRATCH/check-keep/ 2>/dev/null || true
  done
  grep -A3 '^- ' $SCRATCH/cb-result.txt >> $SCRATCH/check-batches.log || true
  rm -rf $SCRATCH/cb $SCRATCH/cb-out
done
echo "fim" >> $SCRATCH/check-batches.log
