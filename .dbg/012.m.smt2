(get-model)
;; contract bump
(define-fun-rec bump ((xs (Seq Int)) (i Int)) (Seq Int) (seq.++ (seq.extract xs 0 i) (seq.++ (seq.unit (+ (seq.nth xs 0) 1)) (seq.extract xs (+ i 1) (seq.len xs)))))
(declare-const xs (Seq Int))
(declare-const i Int)
(assert (forall ((k Int)) (=> (and (>= k 0) (< k (seq.len xs))) (>= (seq.nth xs k) 0)))) ;; requires
(assert (not (forall ((k Int)) (=> (and (>= k 0) (< k (seq.len xs))) (>= (seq.nth (bump xs i) k) 0))))) ;; ensures
(check-sat)
