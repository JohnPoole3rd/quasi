(get-model)
;; contract nadd
(declare-datatype QNat ( (Zero) (Succ (Succ_n QNat))))
(define-fun-rec nadd ((a QNat) (b QNat)) QNat (ite (is-Succ a) (let ( (n (Succ_n a))) (Succ(naddn,b ) )) (ite (is-Zero a) b (Succ(naddn,b ) ))))
(declare-const k QNat)
(declare-const a QNat)
(declare-const b QNat)
(assert true) ;; requires
(assert (not (= (nadd(Succ k ),Zero ) (Succ(naddk,Zero ) )))) ;; ensures
(check-sat)
