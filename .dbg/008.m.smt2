(get-model)
;; contract bump_head
(define-fun-rec bump_head ((xs (Seq Int))) (Seq Int) (seq.++ (seq.extract xs 0 0) (seq.++ (seq.unit (+ (seq.nth xs 0) 1)) (seq.extract xs (+ 0 1) (seq.len xs)))))
(declare-const xs (Seq Int))
(assert (let ((NonEmpty0 xs)) (> (seq.len NonEmpty0) 0))) ;; requires
(assert (not (exists (_m1 Int) (and (>= _m1 0) (< _m1 (seq.len (bump_head xs))) (= (seq.nth (bump_head xs) _m1) (+ (seq.nth xs 0) 1)))))) ;; ensures
(check-sat)
