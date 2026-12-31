(get-model)
;; contract reversed
(define-fun-rec reversed ((xs (Seq Int))) (Seq Int) (quasi_rev xs ))
(declare-const xs (Seq Int))
(assert true) ;; requires
(assert (not (= (seq.len (reversed xs)) (seq.len xs)))) ;; ensures
(check-sat)
