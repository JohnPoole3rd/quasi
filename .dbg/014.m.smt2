(get-model)
;; contract lsum
(declare-datatype QList ( (Nil) (Cons (Cons_head Int) (Cons_tail QList))))
(define-fun-rec lsum ((xs QList)) Int (ite (is-Cons xs) (let ( (head (Cons_head xs)) (tail (Cons_tail xs))) (+ head (lsumtail ))) (ite (is-Nil xs) 0 (+ head (lsumtail )))))
(declare-const h Int)
(declare-const t QList)
(declare-const xs QList)
(assert true) ;; requires
(assert (not (= (lsum(Cons h t ) ) (+ h (lsumt ))))) ;; ensures
(check-sat)
