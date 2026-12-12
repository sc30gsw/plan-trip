---------------------------- MODULE OptimisticLock ----------------------------
\* Model of api/domain/src/lib.rs `Versioned::update`.
\* Editors read the row, then write with the version they read.
\* The store accepts a write only when that version is still current.
EXTENDS Naturals, Sequences

CONSTANTS Editors, MaxWrites

VARIABLES version, history, pc, base

vars == <<version, history, pc, base>>

Init ==
    /\ version = 0
    /\ history = <<>>
    /\ pc = [e \in Editors |-> "idle"]
    /\ base = [e \in Editors |-> 0]

Read(e) ==
    /\ pc[e] = "idle"
    /\ pc' = [pc EXCEPT ![e] = "editing"]
    /\ base' = [base EXCEPT ![e] = version]
    /\ UNCHANGED <<version, history>>

\* `expected == self.version` branch.
Accept(e) ==
    /\ pc[e] = "editing"
    /\ base[e] = version
    /\ version' = version + 1
    /\ history' = Append(history, [editor |-> e, base |-> base[e]])
    /\ pc' = [pc EXCEPT ![e] = "idle"]
    /\ UNCHANGED base

\* `Err(Conflict)` branch: the editor must read again.
Reject(e) ==
    /\ pc[e] = "editing"
    /\ base[e] # version
    /\ pc' = [pc EXCEPT ![e] = "idle"]
    /\ UNCHANGED <<version, history, base>>

Next == \E e \in Editors : Read(e) \/ Accept(e) \/ Reject(e)

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ version \in Nat
    /\ pc \in [Editors -> {"idle", "editing"}]

\* F-001: 複数の Editor が同時に更新しても、受理された更新はすべて直前の version を元にしている（更新が黙って消えない）。
NoLostUpdate == \A i \in 1..Len(history) : history[i].base = i - 1

\* Bounds the search; used as CONSTRAINT in OptimisticLock.cfg.
Bounded == Len(history) <= MaxWrites

\* F-002: version は受理された更新の数と常に等しい。
VersionCountsWrites == version = Len(history)
==============================================================================
