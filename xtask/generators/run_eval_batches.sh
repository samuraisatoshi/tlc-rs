#!/bin/zsh
# Lotes de especificações sorteadas contra o jar: para cada semente, gera 200 especificações
# (gen_eval_specs.py), roda o jar com 2 JVMs de heap limitado, compara com o avaliador novo
# (run_eval_batch.py, que mata quem passa do prazo ou da memória) e apaga tudo o que deu igual; só
# os pares que divergem ficam em $SCRATCH/keep, e o resumo vai para $SCRATCH/batches.log.
#
# Uso: JAR=<tla2tools.jar> SCRATCH=<pasta temporária> run_eval_batches.sh <semente>...
# Pede o binário `target/debug/xtask` (cargo build -p xtask).
set -e
here=${0:A:h}
repo=${here:h:h}
cd $repo
: ${JAR:?"defina JAR com o caminho do tla2tools.jar pinado"}
: ${SCRATCH:?"defina SCRATCH com uma pasta temporária"}
mkdir -p $SCRATCH/keep
for seed in $@; do
  rm -rf $SCRATCH/bx $SCRATCH/bx-out
  python3 -I xtask/generators/gen_eval_specs.py $SCRATCH/bx 200 $seed > /dev/null
  TLARS_JVM_OPTS="-Xmx1g" nice -n 10 target/debug/xtask eval-oracle --jar $JAR --corpus $SCRATCH/bx --out $SCRATCH/bx-out --jobs 2 > $SCRATCH/bx-oracle.log 2>&1 || true
  python3 -I xtask/generators/run_eval_batch.py target/debug/xtask $SCRATCH/bx $SCRATCH/bx-out --rss-mb 2048 --timeout 120 --jobs 2 --show 20 > $SCRATCH/bx-result.txt 2>&1 || true
  echo "semente $seed: $(head -1 $SCRATCH/bx-result.txt)" >> $SCRATCH/batches.log
  grep -A3 "^- " $SCRATCH/bx-result.txt >> $SCRATCH/batches.log || true
  for name in $(grep "^- " $SCRATCH/bx-result.txt | sed 's/^- \([A-Za-z0-9_]*\):.*/\1/'); do
    cp $SCRATCH/bx/$name.tla $SCRATCH/bx/$name.cfg $SCRATCH/keep/ 2>/dev/null || true
    cp $SCRATCH/bx-out/$name.eval $SCRATCH/keep/ 2>/dev/null || true
  done
  rm -rf $SCRATCH/bx $SCRATCH/bx-out
done
echo "fim" >> $SCRATCH/batches.log
