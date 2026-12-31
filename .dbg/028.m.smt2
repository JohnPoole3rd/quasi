(get-model)
;; contract unwrap_or
(declare-datatype QOption ( (Some (Some_value Int)) (None)))
(define-fun-rec unwrap_or ((o QOption) (d Int)) Int (ite (is-None o) d (ite (is-Some o) (let ( (value (Some_value o))) value) d)))
(declare-const o QOption)
(declare-const d Int)
(assert true) ;; requires
(assert (not (and (=> (= o None) (= (unwrap_or o d) d)) (=> (= o (Some0 )) (= (unwrap_or o d) 0))))) ;; ensures
(check-sat)
