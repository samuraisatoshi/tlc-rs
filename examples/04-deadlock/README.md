# Example 04 — The Spaghetti Standoff (`DiningPhilosophers`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Playful Story: Three Hungry Philosophers & Only Three Chopsticks

Picture a tiny round dinner table at a ramen shop.
Sitting around the table are **three very polite, very hungry philosophers**: **Philosopher `0`**, **Philosopher `1`**, and **Philosopher `2`**.
In front of each philosopher is a steaming bowl of noodles.
Here is the catch: the restaurant ran short on silverware and placed **only three single chopsticks** (`Fork 0`, `Fork 1`, `Fork 2`) on the table — **one chopstick between each pair of neighbors**!

To eat a bite of noodles, a philosopher needs **two chopsticks** (the one on their left **and** the one on their right). Every philosopher follows the same simple dinner rule:
1. Think deep thoughts until hungry (`"thinking"`).
2. Grab the chopstick on your **left** and hold onto it (`TakeLeft` -> `"hungry_with_left"`).
3. Wait until the chopstick on your **right** is free on the table, then grab it (`TakeRight` -> `"eating"`).
4. Eat happily and put **both** chopsticks back on the table (`PutDownBoth` -> `"thinking"`).

Sounds harmless, right? If Philosopher `0` gets hungry first, they grab `Fork 0`, grab `Fork 1`, eat, and put both down. Everything works!

**Now watch what happens if the dinner bell rings and all three reach to their left at the exact same second:**
- **Philosopher `0`** holds `Fork 0` in their left hand and stares at `Fork 1`... which is in **Philosopher `1`'s** hand!
- **Philosopher `1`** holds `Fork 1` in their left hand and stares at `Fork 2`... which is in **Philosopher `2`'s** hand!
- **Philosopher `2`** holds `Fork 2` in their left hand and stares at `Fork 0`... which is in **Philosopher `0`'s** hand!

Nobody stole a chopstick from anyone else. Nobody broke a single etiquette rule (`NoSharedFork` is `100%` respected!). Yet nobody will ever put their left chopstick down until they eat, and nobody can eat until their neighbor puts a chopstick down. **All three sit frozen like statues forever while the noodles go cold.** That freeze is a **Deadlock**!

```mermaid
flowchart LR
    P0(("🧘 Phil 0<br/>wants Fork 1")) -- "holds left" --> F0["🥢 Fork 0"]
    F0 -. "wanted as right by" .-> P2(("🧘 Phil 2<br/>wants Fork 0"))
    P2 -- "holds left" --> F2["🥢 Fork 2"]
    F2 -. "wanted as right by" .-> P1(("🧘 Phil 1<br/>wants Fork 2"))
    P1 -- "holds left" --> F1["🥢 Fork 1"]
    F1 -. "wanted as right by" .-> P0
```

---

## 2. Where This Freezes Real Backend Systems on Friday Night

Replace "Philosophers" with **bank transfer workers** and "Chopsticks" with **Postgres row locks (`SELECT ... FOR UPDATE`)**:

- **Request A**: Transfer `$10` from **Account `0`** to **Account `1`** -> locks Account `0`, waits for Account `1`.
- **Request B**: Transfer `$20` from **Account `1`** to **Account `2`** -> locks Account `1`, waits for Account `2`.
- **Request C**: Transfer `$30` from **Account `2`** to **Account `0`** -> locks Account `2`, waits for Account `0`.

Every unit test with a single transfer passes `100%`. Load testing one account pair often misses it. Then payday arrives, three circular transfers collide within the same `5 ms` window, and your connection pool hangs!

---

## 3. Decoding `DiningPhilosophers.tla` Line-by-Line (No Math Degree Needed!)

Let's translate every piece of `DiningPhilosophers.tla` into plain JavaScript/Python:

| Line in `DiningPhilosophers.tla` | Plain Code Equivalent | What It Means at the Dinner Table |
|---|---|---|
| `Philosophers == 0..2` | `const Philosophers = [0, 1, 2]` | Seats `0`, `1`, and `2` around the table |
| `LeftFork(p) == p` | `leftFork = (p) => p` | Phil `0`'s left is Fork `0`; Phil `1`'s is `1`; Phil `2`'s is `2` |
| `RightFork(p) == (p + 1) % 3` | `rightFork = (p) => (p + 1) % 3` | Modulo `% 3` closes the round table! Phil `2`'s right wraps around to **Fork `0`** |
| `forkHolder = [f \in Philosophers \|-> -1]` | `forkHolder = { 0: -1, 1: -1, 2: -1 }` | `-1` means the chopstick is lying free on the table |
| `forkHolder[LeftFork(p)] = -1` | `if (forkHolder[leftFork(p)] === -1)` | You can only pick up a chopstick if nobody holds it |
| `state' = [state EXCEPT ![p] = "hungry_with_left"]` | `nextState = { ...state, [p]: "hungry_with_left" }` | Update **only** philosopher `p`'s status for the next moment |
| `\E p \in Philosophers : TakeLeft(p) \/ ...` | Pick **any** philosopher `p` who can legally make a move | `tlc-rs` branches and tries **every possible seating order**! |
| `NoSharedFork` (`lines 37-40`) | Assertion: two eating neighbors never hold the same chopstick | Proves safety is **not** violated — nobody ever wrestles over one chopstick! |

---

## 4. Why `DiningPhilosophers.cfg` Has Only Three Lines

```text
INIT Init
NEXT Next
INVARIANT NoSharedFork
```

1. **Why `3` philosophers (`0..2`) instead of `5`?**: Dijkstra's original `1965` story used `5` philosophers (`~200+` states), while **`3` is the smallest circle where your left chopstick and right chopstick are two different chopsticks**. Fewer philosophers = `14` states total and a crisp `4`-step bug movie!
2. **Why keep `INVARIANT NoSharedFork` if it never fails?**: To teach a huge engineering lesson! Notice that `tlc-rs` exits with **`exit=11` (`DEADLOCK_REACHED`)**, **not** `exit=12` (`INVARIANT_VIOLATED`). All your data-integrity assertions (`NoSharedFork`) can be `100%` green while your production server is completely frozen!
3. **Why did we NOT pass `-deadlock` on the CLI?**: In TLC, `-deadlock` actually *disables* deadlock checking. By leaving the default check **ON**, `tlc-rs` inspects every reachable state and asks: *"Can at least one philosopher move from here?"* When the answer is **"Zero moves left!"**, it catches the freeze red-handed!

---

## 5. Watch the `4`-Frame Freeze Movie in `report.tsv`

Open [`report.tsv`](report.tsv) (or [`report.html`](report.html) in a browser) and read the `STEP_DELTA` frames like a comic strip:

- **Frame 1 (`<Init>`)**: Everyone is `"thinking"`, and all three chopsticks sit on the table (`forkHolder = 0:>-1, 1:>-1, 2:>-1`).
- **Frame 2 (`TakeLeft` by Phil `0`)**: Phil `0` picks up `Fork 0` (`forkHolder[0] = 0`). `Fork 1` and `Fork 2` are still on the table.
- **Frame 3 (`TakeLeft` by Phil `1`)**: Before Phil `0` can reach for `Fork 1`, **Phil `1` snatches `Fork 1`!** (`forkHolder[1] = 1`).
- **Frame 4 (`TakeLeft` by Phil `2`)**: **Phil `2` snatches the last chopstick, `Fork 2`!** (`forkHolder = 0:>0, 1:>1, 2:>2`).
  - Can anyone `TakeLeft`? No, everyone already holds their left chopstick.
  - Can anyone `TakeRight`? No, `forkHolder` has zero `-1` entries left!
  - Can anyone `PutDownBoth`? No, nobody reached `"eating"`!
  - **`WHAT: DEADLOCK_REACHED (exit=11)` in `2 ms`!**

---

## 6. How Do You Fix It in Real Life (and in TLA+)?

Break the circle with **Global Lock Ordering** — the exact same rule used in Postgres and Linux kernel mutexes:
> **"Always lock the lower-numbered ID first (`min`), then the higher-numbered ID (`max`)!"**

For Philosophers `0` and `1`, their left fork (`0 < 1`, `1 < 2`) is already the smaller number.
For **Philosopher `2`**, the chopsticks around them are `Fork 2` and `Fork 0`. Instead of grabbing `Fork 2` first, make Philosopher `2` reach for **`Fork 0` first**! Now if `Phil 0` already holds `Fork 0`, `Phil 2` waits **empty-handed**, leaving `Fork 2` free on the table so `Phil 1` can eat, finish, and unblock the whole table!
