(declare-const xs (Seq Int))
(assert (> (seq.len xs) 0))
(assert (not (exists x1 (and (>= 0 0) (= (seq.len xs) (seq.len xs))))))
(check-sat)
