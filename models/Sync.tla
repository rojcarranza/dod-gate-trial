---- MODULE Sync ----
\* A sender counts the messages it sent, and a receiver those it got.
EXTENDS Naturals
CONSTANT Checks
VARIABLES sent, got
vars == <<sent, got>>
Init == sent = 0 /\ got = 0
Send == sent < 3 /\ sent' = sent + 1 /\ UNCHANGED got
Take == (Checks => got < sent) /\ got < 3 /\ got' = got + 1 /\ UNCHANGED sent
Done == sent = 3 /\ got = 3 /\ UNCHANGED vars
Next == Send \/ Take \/ Done
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
NoneInvented == got <= sent
AllArrive == <>(got = 3)
====
