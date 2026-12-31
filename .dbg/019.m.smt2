(get-model)
;; contract area
(declare-datatype QShape ( (Circle (Circle_r Real)) (Rect (Rect_w Real) (Rect_h Real))))
(define-fun-rec area ((s QShape)) Real (ite (is-Rect s) (let ( (w (Rect_w s)) (h (Rect_h s))) (* w h)) (ite (is-Circle s) (let ( (r (Circle_r s))) (* (* 3.0 r) r)) (* w h))))
(declare-const s QShape)
(assert true) ;; requires
(assert (not (and (= (area(Circle 2.0 ) ) 12.0) (= (area(Rect 3.0 4.0 ) ) 12.0)))) ;; ensures
(check-sat)
