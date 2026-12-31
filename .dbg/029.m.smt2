(get-model)
;; contract congruence
(declare-fun h (Int) Int)
(define-fun-rec congruence ((a Int) (b Int)) Bool (= (ha ) (hb )))
(declare-const a Int)
(declare-const b Int)
(assert (= a b)) ;; requires
(assert (not (= (ha ) (hb )))) ;; ensures
(check-sat)
