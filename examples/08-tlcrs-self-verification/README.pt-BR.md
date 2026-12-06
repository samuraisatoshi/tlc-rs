# Exemplo 08 — Provando do Próprio Veneno: O `tlc-rs` Verificando o Próprio `tlc-rs`

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História Lúdica: O Médico que Esqueceu de Fazer o Próprio Check-up

Imagine construir um aparelho de ressonância magnética ultrarrápido, examinar sete pacientes e esquecer de testar a própria fonte de energia do aparelho!
Quando escrevemos de primeira o protocolo de `pause` paralelo e o classificador de veredito `5W2H` direto em Rust, uma revisão adversarial apontou bugs clássicos de máquina de estados e concorrência:
1. **Auto-parentamento no `TraceLog` (`C-1`)**: devolver itens não expandidos do lote pela `commit_batch` fazia o estado apontar para **ele mesmo** como pai (`S -> S`), quebrando o `-recover`!
2. **Perda no meio do passo (`C-2`)**: interromper um worker logo após `fps.put(succ)` e antes de `enqueue(succ)` deixava `succ` marcado como visitado sem jamais explorar seus filhos!
3. **Impaciência do Watchdog (`C-3`)**: o relógio de parada forçada (`3s`) continuava correndo enquanto o arquivo `vars.chkpt` ainda estava sendo gravado!
4. **Rodapé cortado e `TLCSet("exit", TRUE)` (`L-1`, `L-2`, `L-3`)**: guardar só as primeiras `4.096` linhas perdia o rodapé em modelos verbosos (`PrintT`), e encerrar cedo com `queue > 0` marcava `proof=yes` indevidamente!

Em vez de remendar o Rust na tentativa e erro, **colocamos o próprio `tlc-rs` para auditar os protocolos internos do `tlc-rs` em `1 ms`**:

```mermaid
flowchart LR
    BUG["Protocolo Rust com Bug<br/>(BuggyProtocol = TRUE)"] -->|"tlc-rs (1 ms)"| E12["EXIT 12: INVARIANT_VIOLATED<br/>Flagra rastro S -> S e falso proof!"]
    FIX["Protocolo Limpo por Fronteira<br/>(BuggyProtocol = FALSE)"] -->|"tlc-rs -coverage 1 (2 ms)"| E0["EXIT 0: VALID_EXHAUSTIVE<br/>24 / 24 + 12 / 12 estados provados!"]
    E0 --> RUST["Implementado em Rust<br/>(parallel.rs, watchdog.rs, parse.rs)"]
```

---

## 2. Os Três Modelos de Autoverificação Nesta Pasta

### Modelo A — `TlcrsPauseCheckpoint.tla` (`24` estados distintos)
- **`TlcrsPauseCheckpoint_Buggy.cfg` (`BuggyProtocol = TRUE`)**: viola `TraceNeverSelfParented` em `4` passos (`exit=12`, [`report-pause-buggy.tsv`](report-pause-buggy.tsv), [`explain-pause-buggy.txt`](explain-pause-buggy.txt)).
- **`TlcrsPauseCheckpoint.cfg` (`BuggyProtocol = FALSE`)**: prova `5` invariantes concorrentes (`TraceNeverSelfParented`, `NoOrphanSeenSuccessorOnCheckpoint`, `NeverHardKilledDuringCheckpoint`, `NoPauseTimeSplitBrain`, `PauseGuaranteesSavedCheckpoint`) com `0` ações mortas ([`report-pause.tsv`](report-pause.tsv)).

### Modelo B — `TlcrsVerdictSoundness.tla` (`15` estados distintos)
- **`TlcrsVerdictSoundness_Buggy.cfg` (`BuggyClassifier = TRUE`)**: viola `ChattyExhaustiveStillProves` / `CrossChannelParity` (`exit=12`, [`report-verdict-buggy.tsv`](report-verdict-buggy.tsv), [`explain-verdict-buggy.txt`](explain-verdict-buggy.txt)).
- **`TlcrsVerdictSoundness.cfg` (`BuggyClassifier = FALSE`)**: prova `ProofImpliesZeroQueue`, `ChattyExhaustiveStillProves`, `NeverSilentZeroByteOutput` e `CrossChannelParity` entre `5W2H`, Coach e `tlcrs.trace.v1` ([`report-verdict.tsv`](report-verdict.tsv)).

### Modelo C — `TlcrsAddonSecurityPolicy.tla` (`1.536` estados distintos, PlusCal)
- **`TlcrsAddonSecurityPolicy_Buggy.cfg` (`BuggyConfinement = TRUE`)**: flagra fuga de `--tlcrs-mcp-root` via pasta-pai *symlinkada* (`symlink_parent_missing_leaf`, `exit=12`, [`report-addon-buggy.tsv`](report-addon-buggy.tsv)).
- **`TlcrsAddonSecurityPolicy.cfg` (`BuggyConfinement = FALSE`)**: prova exaustivamente `ClassicCliSovereignty` (zero interferência no CLI clássico), `NoRootEscape`, `ReadonlyZeroDiskMutation`, `StatelessNoBackgroundState` e `LeadingDashNeverExecutes` ([`report-addon.tsv`](report-addon.tsv)).
