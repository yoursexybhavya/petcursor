(() => {
    "use strict";
    (function(Ye) {
        const _e = Math.PI / 180,
            lt = () => ({
                root: {
                    x: 0,
                    y: 0,
                    z: 0,
                    yaw: 0,
                    pitch: 0,
                    roll: 0,
                    pivotY: 0,
                    squash: 1
                },
                pelvis: {
                    x: 0,
                    y: 25,
                    z: -15,
                    roll: 0
                },
                chest: {
                    x: 0,
                    y: 27,
                    z: 13,
                    roll: 0
                },
                head: {
                    x: 0,
                    y: 50,
                    z: 22,
                    yaw: 0,
                    pitch: 0,
                    roll: 0
                },
                earL: {
                    pitch: 0,
                    splay: 0
                },
                earR: {
                    pitch: 0,
                    splay: 0
                },
                legFL: {
                    x: 10,
                    y: 0,
                    z: 17,
                    curl: 0
                },
                legFR: {
                    x: -10,
                    y: 0,
                    z: 17,
                    curl: 0
                },
                legBL: {
                    x: 10,
                    y: 0,
                    z: -17,
                    curl: 0
                },
                legBR: {
                    x: -10,
                    y: 0,
                    z: -17,
                    curl: 0
                },
                tail: {
                    lift: 35 * _e,
                    side: 0,
                    curlUp: 40 * _e,
                    curlSide: 0,
                    wave: 0,
                    phase: 0,
                    ground: 1
                },
                eyes: {
                    open: 1,
                    lookX: 0,
                    lookY: 0,
                    happy: 0,
                    dizzy: 0,
                    phase: 0
                },
                mouth: {
                    open: 0
                },
                spinner: {
                    alpha: 0,
                    phase: 0
                },
                shadow: {
                    alpha: 1,
                    scale: 1
                },
                fx: {
                    zzz: 0,
                    hearts: 0,
                    stars: 0,
                    impactL: 0,
                    impactR: 0,
                    purr: 0,
                    meow: 0,
                    loud: 1,
                    boil: 0,
                    phase: 0
                }
            }),
            l = new Set(["root.yaw", "root.roll", "root.pitch", "head.yaw", "tail.phase"]),
            ve = (ge, ee) => {
                for (const H in ee) ge[H] && Object.assign(ge[H], ee[H]);
                return ge
            },
            S = ge => ve(lt(), ge || {}),
            q = ge => Math.atan2(Math.sin(ge), Math.cos(ge)),
            Ze = (ge, ee, H) => {
                const ye = {};
                for (const Ne in ge) {
                    ye[Ne] = {};
                    for (const we in ge[Ne]) {
                        const ze = ge[Ne][we],
                            rt = ee[Ne][we];
                        ye[Ne][we] = l.has(Ne + "." + we) ? ze + q(rt - ze) * H : ze + (rt - ze) * H
                    }
                }
                return ye
            };
        Ye.CatPose = {
            rest: lt,
            make: S,
            merge: ve,
            lerp: Ze,
            wrap: q,
            DEG: _e
        }, typeof module < "u" && (module.exports = Ye.CatPose)
    })(typeof globalThis < "u" ? globalThis : window),
    function(Ye) {
        "use strict";
        const _e = {
                elev: 22,
                head: .8,
                headPull: .85
            },
            lt = _e.elev * Math.PI / 180,
            l = Math.sin(lt),
            ve = Math.cos(lt),
            {
                sin: S,
                cos: q,
                sqrt: Ze,
                abs: ge,
                min: ee,
                max: H,
                PI: ye,
                hypot: Ne,
                atan2: we
            } = Math,
            ze = ye * 2,
            rt = {
                ink: "#050505",
                sticker: "#F6F6F3",
                rim: "#414141",
                amber: "#EAB73C",
                grey: "#8d8d8d",
                shadow: "0,0,0"
            },
            Wt = {
                skull: [26, 20, 21.5],
                thigh: 11.5,
                shin: 11,
                upper: 10.5,
                fore: 10.5,
                tailN: 12,
                tailLen: 52,
                tailR0: 4.5,
                tailR1: 1.7,
                outline: 3.1,
                eyeAz: .485,
                eyeEl: .12,
                eyeR: 5.6,
                eyeW: 1.5,
                spinEl: .99,
                spinR: 7.4,
                spokeL: 5.4,
                spokeW: 3.5
            },
            _t = {
                black: {
                    label: "Black cat",
                    fur: rt.ink,
                    rim: rt.rim,
                    eye: rt.amber,
                    lid: rt.amber,
                    pupil: null,
                    spin: [
                        [255, 255, 255],
                        [62, 62, 62]
                    ],
                    stripe: null,
                    mouth: "#A32A38"
                },
                orange: {
                    label: "Orange striped cat",
                    fur: "#EE8E35",
                    rim: "#B4520F",
                    eye: "#FFF3D6",
                    lid: "#4A1F06",
                    pupil: "#1D0D04",
                    spin: [
                        [255, 255, 255],
                        [190, 92, 20]
                    ],
                    stripe: "#C55F14",
                    mouth: "#6B1420"
                }
            },
            Zt = {
                dim: Wt,
                head: _e.head,
                headPull: _e.headPull,
                scale: 1,
                body: {
                    pelvis: [14.8, 19],
                    mid: [14.4, 19],
                    chest: [14.6, 16.4],
                    neck: [10.6, 12.6],
                    front: [7.4, 6.4],
                    back: [
                        [8.6, 12],
                        [7.2, 9.5]
                    ],
                    paw: 5.1,
                    foot: [4.5, 7, 5.2]
                },
                earMelt: 2,
                word: "MEOW",
                eyes: !0,
                mouth: !0
            },
            on = {
                cat: Zt
            };
        let Qe = "black",
            Oe = _t.black,
            ke = Zt,
            Ee = Wt;

        function $t(e) {
            Oe = _t[e] || _t[Qe], ke = on[Oe.animal || "cat"], Ee = ke.dim
        }

        function wt(e, o) {
            const f = on[e] = Object.assign({}, Zt, o, {
                dim: Object.assign({}, Wt, o.dim),
                body: Object.assign({}, Zt.body, o.body)
            });
            for (const z in o.coats) _t[z] = Object.assign({
                animal: e,
                stripe: null
            }, o.coats[z]);
            return f
        }
        const Ge = (e, o, f) => e < o ? o : e > f ? f : e,
            nt = (e, o, f) => {
                const z = Ge((e - o) / (f - o), 0, 1);
                return z * z * (3 - 2 * z)
            },
            Ae = (e, o, f) => e + (o - e) * f,
            ue = (e, o, f) => ({
                x: e,
                y: o,
                z: f
            }),
            Ie = (e, o, f = 1) => ue(e.x + o.x * f, e.y + o.y * f, e.z + o.z * f),
            he = (e, o) => ue(e.x - o.x, e.y - o.y, e.z - o.z),
            Dt = (e, o) => e.x * o.x + e.y * o.y + e.z * o.z,
            ln = e => Ne(e.x, e.y, e.z),
            ot = (e, o) => {
                const f = ln(e);
                return f > 1e-6 ? ue(e.x / f, e.y / f, e.z / f) : o || ue(0, 0, 1)
            },
            ht = (e, o, f) => ue(Ae(e.x, o.x, f), Ae(e.y, o.y, f), Ae(e.z, o.z, f)),
            At = (e, o) => ue(e.y * o.z - e.z * o.y, e.z * o.x - e.x * o.z, e.x * o.y - e.y * o.x),
            Yt = (e, o, f, z) => {
                const p = 1 - z,
                    g = p * p,
                    F = 2 * p * z,
                    T = z * z;
                return ue(e.x * g + o.x * F + f.x * T, e.y * g + o.y * F + f.y * T, e.z * g + o.z * F + f.z * T)
            },
            cn = (e, o, f) => {
                const z = q(f),
                    p = S(f),
                    g = Dt(e, o) * (1 - z),
                    F = At(o, e);
                return ue(e.x * z + F.x * p + o.x * g, e.y * z + F.y * p + o.y * g, e.z * z + F.z * p + o.z * g)
            },
            et = e => ({
                x: e.x,
                y: e.z * l - e.y * ve,
                depth: e.z * ve + e.y * l
            });

        function Xt(e) {
            const o = Ge(e.squash == null ? 1 : e.squash, .4, 2),
                f = 1 / Ze(o),
                z = e.pivotY || 0,
                p = q(e.yaw),
                g = S(e.yaw),
                F = q(e.pitch),
                T = S(e.pitch),
                m = q(e.roll),
                d = S(e.roll),
                R = (w, O, B) => {
                    const re = w * m - O * d,
                        j = w * d + O * m,
                        P = j * F - B * T,
                        D = j * T + B * F;
                    return ue(re * p + D * g, P, -re * g + D * p)
                },
                M = {
                    lift: 0,
                    kx: f,
                    sq: o,
                    dir: w => R(w.x, w.y, w.z),
                    vec: w => R(w.x * f, w.y * o, w.z * f),
                    pt: w => {
                        const O = R(w.x * f, w.y * o - z, w.z * f);
                        return ue(O.x + e.x, O.y + z + e.y + M.lift, O.z + e.z)
                    }
                };
            return M
        }

        function Bn(e, o, f, z, p) {
            let g = he(o, e),
                F = ln(g);
            const T = (f + z) * .985;
            let m = o;
            if (F > T) {
                const B = ee(F / T, 1.7);
                f *= B, z *= B, F > T * 1.7 && (m = Ie(e, g, T * 1.7 / F), g = he(m, e), F = T * 1.7)
            }
            const d = ot(g, ue(0, -1, 0)),
                R = H(F, ge(f - z) + .5);
            let M = Ie(p, d, -Dt(p, d));
            ln(M) < .05 && (M = Ie(ue(0, 1, 0), d, -d.y)), M = ot(M, ue(0, 1, 0));
            const w = Ge((f * f - z * z + R * R) / (2 * R), -f, f),
                O = Ze(H(0, f * f - w * w));
            return {
                knee: Ie(Ie(e, d, w), M, O),
                paw: m
            }
        }

        function yn(e) {
            const o = e,
                f = Xt(o.root),
                z = ue(o.pelvis.x, o.pelvis.y, o.pelvis.z),
                p = ue(o.chest.x, o.chest.y, o.chest.z),
                g = he(p, z),
                F = ot(g),
                T = ln(g),
                m = nt(F.y, .05, .85),
                d = ot(ue(g.x, 0, H(g.z, -6) + 9 + 6 * m)),
                R = ue(d.z, 0, -d.x),
                M = (je, Y, Ue, ae, Fe, De) => {
                    const it = q(De),
                        qt = S(De),
                        kt = Y * Ue,
                        Et = -ae,
                        wn = kt * it - Et * qt,
                        an = kt * qt + Et * it;
                    return Ie(Ie(ue(je.x, je.y + an, je.z), R, wn), d, Fe)
                };
            let w = ue(-d.x * m, 1 - m, -d.z * m);
            w = ot(Ie(w, F, -Dt(w, F)), ue(0, 1, 0));
            const O = Ge(1.5 + (28 - T) * .35, -2, 7),
                B = Ie(ht(z, p, .5), w, O),
                re = 8 - ee(f.pt(z).y - o.root.y, f.pt(p).y - o.root.y);
            f.lift = H(0, re);
            const j = o.head,
                P = q(j.yaw),
                D = S(j.yaw),
                t = q(j.pitch),
                i = S(j.pitch),
                r = q(j.roll),
                c = S(j.roll),
                b = (je, Y, Ue) => {
                    const ae = je * r - Y * c,
                        Fe = je * c + Y * r,
                        De = Fe * t - Ue * i,
                        it = Fe * i + Ue * t;
                    return ue(ae * P + it * D, De, -ae * D + it * P)
                },
                y = ke.head,
                a = f.vec(b(y, 0, 0)),
                x = f.vec(b(0, y, 0)),
                u = f.vec(b(0, 0, y)),
                k = f.pt(ht(p, ue(j.x, j.y, j.z), ke.headPull)),
                E = Ee.skull,
                V = Ne(a.y * E[0], x.y * E[1], u.y * E[2]);
            k.y += H(0, V - (k.y - o.root.y));
            const se = (je, Y, Ue) => ue(k.x + a.x * je + x.x * Y + u.x * Ue, k.y + a.y * je + x.y * Y + u.y * Ue, k.z + a.z * je + x.z * Y + u.z * Ue),
                fe = {},
                U = (je, Y, Ue, ae) => {
                    const Fe = Ue ? M(p, Y, 8.6, 5 + 1 * m, 1 + 9.5 * m, o.chest.roll || 0) : M(z, Y, 9.2 + 2 * m, 5 - 4 * m, 2.5 * m, o.pelvis.roll || 0),
                        De = nt(ae.y, 4, 16),
                        it = Ge(ae.curl || 0, 0, 1),
                        qt = ot(Ie(ue(.1 * Y, 0, 1), d, .6)),
                        kt = ue(ae.x, ae.y + 4.6, ae.z),
                        Et = ot(he(kt, Fe), ue(0, -1, 0)),
                        wn = At(Et, R),
                        an = Ue ? -1 : 1,
                        An = Ie(Ie(ue(wn.x * an, wn.y * an, wn.z * an), Ue ? ue(0, 1, 0) : d, .7 * an * Dt(Et, R) ** 2), R, .28 * Y),
                        hn = Ue ? Bn(Fe, kt, Ee.upper, Ee.fore, An) : Bn(Fe, kt, Ee.thigh, Ee.shin, An),
                        Wn = ot(Ie(ot(he(hn.paw, hn.knee), ue(0, -1, 0)), d, Ue ? .9 : 0));
                    let Sn = ot(ht(qt, Wn, De * .85), qt);
                    Sn = ot(ht(Sn, ue(0, -1, -.25), it * .8), qt);
                    const Dn = Ie(hn.paw, Sn, 1.8);
                    Dn.y -= .2, fe[je] = {
                        hip: f.pt(Fe),
                        knee: f.pt(hn.knee),
                        paw: f.pt(hn.paw),
                        foot: f.pt(Dn),
                        toe: f.pt(Ie(Dn, Sn, 6.5)),
                        dir: Sn,
                        _side: Y,
                        _front: Ue,
                        floor: f.pt(ue(ae.x, ae.y, ae.z))
                    }
                };
            U("legFL", 1, !0, o.legFL), U("legFR", -1, !0, o.legFR), U("legBL", 1, !1, o.legBL), U("legBR", -1, !1, o.legBR);
            const X = o.tail,
                A = Ee.tailN,
                Z = Ee.tailLen / A;
            let W = ue(-d.x * q(X.lift), S(X.lift), -d.z * q(X.lift)),
                h = ue(d.x * S(X.lift), q(X.lift), d.z * S(X.lift));
            W = cn(W, ue(0, 1, 0), -X.side), h = cn(h, ue(0, 1, 0), -X.side);
            let C = Ie(Ie(Ie(z, F, -9 - 1 * m), d, -3 - 7 * m), w, 3 * (1 - m));
            W = f.dir(W), h = f.dir(h);
            const J = [f.pt(C)],
                le = o.root.y,
                be = Ge(X.ground == null ? 1 : X.ground, 0, 1),
                qe = je => Ae(Ee.tailR0, Ee.tailR1, Math.pow(je / A, .9));
            be && (J[0].y = H(J[0].y, Ae(J[0].y, le + qe(0), be)));
            let xe = 0,
                Ft = f.dir(ue(-d.x, 0, -d.z));
            {
                const je = f.dir(cn(ue(-d.x, 0, -d.z), ue(0, 1, 0), -X.side)),
                    Y = Ne(je.x, je.z);
                Ft = Y > .05 ? {
                    x: je.x / Y,
                    z: je.z / Y
                } : {
                    x: 0,
                    z: 1
                }
            }
            for (let je = 1; je <= A; je++) {
                const Y = At(h, W),
                    Ue = je / A,
                    ae = (X.wave || 0) * S((X.phase || 0) - 3.6 * Ue) * (.15 + .85 * Ue),
                    Fe = (X.curlSide || 0) / A + (ae - xe),
                    De = (X.curlUp || 0) / A;
                xe = ae;
                const it = ot(Ie(Ie(W, Y, -Math.tan(Ge(Fe, -1.2, 1.2))), h, 0)),
                    qt = Ie(ue(it.x * q(De), it.y * q(De), it.z * q(De)), h, S(De));
                h = ot(Ie(h, it, -S(De) / H(.2, q(De)))), W = ot(qt), h = ot(Ie(h, W, -Dt(h, W)));
                const kt = J[je - 1];
                let Et = Ie(kt, W, Z);
                const wn = le + qe(je);
                if (be && Et.y < wn) {
                    const an = Et,
                        An = h,
                        hn = ee(1, (wn - Et.y) / Z),
                        Wn = Ae(Et.y, wn, be),
                        Sn = Ge(Wn - kt.y, -Z, Z),
                        Dn = Ze(H(.05, Z * Z - Sn * Sn)),
                        fo = H(0, .45 - (W.x * Ft.x + W.z * Ft.z));
                    let oo = W.x + Ft.x * fo,
                        lo = W.z + Ft.z * fo;
                    const uo = Ne(oo, lo);
                    oo /= uo, lo /= uo, Et = ue(kt.x + oo * Dn, Wn, kt.z + lo * Dn), W = ot(he(Et, kt)), h = Ie(h, ue(0, 1, 0), 3 * hn * be), h = ot(Ie(h, W, -Dt(h, W)), ue(0, 1, 0)), be < 1 && (Et = ht(an, Et, be), W = ot(he(Et, kt)), h = ht(An, h, be), h = ot(Ie(h, W, -Dt(h, W)), An))
                } {
                    const an = Ne(W.x, W.z),
                        An = Ft.x * (1 - an) + W.x,
                        hn = Ft.z * (1 - an) + W.z,
                        Wn = Ne(An, hn) || 1;
                    Ft = {
                        x: An / Wn,
                        z: hn / Wn
                    }
                }
                J.push(Et)
            }
            const _ = {
                    pelvis: f.pt(z),
                    chest: f.pt(p),
                    spine: f.pt(ht(ht(z, p, .5), B, .5))
                },
                Ke = Ie(p, F, 6),
                dt = ue(Ke.x, Ke.y, Ke.z),
                zt = ht(f.pt(dt), k, .45),
                Ct = (je, Y) => {
                    if (ke.ears) {
                        const Fe = ke.ears(je, Y, !1, rn),
                            De = Fe[0],
                            it = Fe[Fe.length - 1];
                        return {
                            tip: se(De.x, De.y, De.z),
                            base: se(it.x, it.y, it.z)
                        }
                    }
                    const Ue = me(je, Y, 0),
                        ae = me(je, Y, Re.H);
                    return {
                        base: se(ae.x, ae.y, ae.z),
                        tip: se(Ue.x, Ue.y, Ue.z)
                    }
                },
                vt = {
                    root: ue(o.root.x, o.root.y, o.root.z),
                    pelvis: _.pelvis,
                    spine: _.spine,
                    chest: _.chest,
                    neck: zt,
                    head: k,
                    earL: Ct(1, o.earL),
                    earR: Ct(-1, o.earR),
                    legFL: fe.legFL,
                    legFR: fe.legFR,
                    legBL: fe.legBL,
                    legBR: fe.legBR,
                    tail: J,
                    headAxes: {
                        x: a,
                        y: x,
                        z: u
                    }
                };
            return vt.tail.forEach((je, Y) => {
                vt["tail" + Y] = je
            }), Object.defineProperty(vt, "_", {
                value: {
                    F: f,
                    mid: f.pt(B),
                    neckCtl: f.pt(dt),
                    back: f.dir(w),
                    up: m,
                    sl: T,
                    tr: qe,
                    hp: se
                },
                enumerable: !1
            }), vt
        }
        const Re = {
                tipX: 15.5,
                tipY: 41,
                tipZ: -2.5,
                H: 25
            },
            de = (e, o, f) => o * Math.pow(1 - Math.pow(1 - ee(e / 34, 1), f), .86),
            ce = e => ({
                o: 1 + de(e, 10.4, 1.9),
                i: 1 + de(e, 12.5, 1.6),
                th: 1 + de(e, 9.5, 1.5)
            });

        function me(e, o, f) {
            const z = ce(f),
                p = nt(-f, -34, -10);
            let g = Re.tipX + (z.o - z.i) / 2,
                F = Re.tipY - f,
                T = Re.tipZ + .06 * f;
            const m = 15,
                d = 13,
                R = -2,
                M = -(o.pitch || 0) * p,
                w = -(o.splay || 0) * p;
            let O = g - m,
                B = F - d,
                re = T - R,
                j;
            return j = B * q(M) - re * S(M), re = B * S(M) + re * q(M), B = j, j = O * q(w) - B * S(w), B = O * S(w) + B * q(w), O = j, {
                x: e * (m + O),
                y: d + B,
                z: R + re,
                hw: (z.o + z.i) / 2,
                th: z.th,
                a: M,
                b: e * w
            }
        }
        const Q = 150,
            te = Float64Array,
            K = new te(Q),
            Pe = new te(Q),
            pt = new te(Q),
            He = new te(Q),
            ft = new te(Q),
            We = new te(Q),
            Se = new te(Q),
            yt = new te(Q),
            at = new te(Q),
            G = new te(Q),
            St = new te(Q),
            xt = new te(Q),
            dn = new te(Q),
            ut = new te(Q),
            jt = new te(Q),
            Lt = new te(Q),
            Rt = new te(Q),
            Jt = new te(Q),
            zn = new te(Q),
            fn = new te(Q),
            vn = new te(Q),
            Qt = new te(Q),
            Vt = new te(Q),
            Le = new Uint8Array(Q),
            Te = 48,
            n = new te(Te),
            s = new te(Te);
        for (let e = 0; e < Te; e++) n[e] = q(e / Te * ze), s[e] = S(e / Te * ze);
        const v = new te(Q * Te),
            L = new te(Q * Te),
            N = new te(Q * Te),
            I = new te(Q * Te),
            Be = .34,
            pe = .13,
            Xe = 34;
        let ne = 0,
            Me = [];
        const $e = 0,
            st = 5,
            $ = 6,
            Tt = 7,
            mt = 8;

        function sn(e, o, f, z, p, g, F, T, m) {
            const d = ne++;
            if (m != null) {
                const r = Ze(g),
                    c = o.y - m;
                if (c < r) {
                    const b = H(.3, c / r),
                        y = Math.pow(b, -.22);
                    z *= b * y, F *= b * y, g *= b * b, f *= y * y, p *= y * y, T *= y * y
                }
            }
            Le[d] = e, He[d] = o.y, K[d] = o.x, Pe[d] = o.z * l - o.y * ve, pt[d] = o.z * ve + o.y * l;
            const R = f,
                M = p * l - z * ve,
                w = T * l * l - 2 * F * l * ve + g * ve * ve,
                O = p * ve + z * l,
                B = T * l * ve + F * (l * l - ve * ve) - g * l * ve,
                re = T * ve * ve + 2 * F * l * ve + g * l * l;
            Se[d] = R, yt[d] = M, at[d] = w, G[d] = O, St[d] = B;
            const j = H(R * w - M * M, 1e-6);
            xt[d] = w / j, dn[d] = -M / j, ut[d] = R / j, jt[d] = xt[d] * O + dn[d] * B, Lt[d] = dn[d] * O + ut[d] * B, Rt[d] = H(0, re - (jt[d] * O + Lt[d] * B)), ft[d] = H(R, w) * 1.001 + .001, ft[d] = R + w, We[d] = Ze((R + w) / 2);
            const P = Math.exp(-H(0, o.y) / Xe),
                D = Be * P,
                t = pe * P,
                i = Xe * (1 - P);
            Jt[d] = o.x + Be * i, zn[d] = o.z + pe * i, fn[d] = f + 2 * D * z + D * D * g, vn[d] = p + D * F + t * z + D * t * g, Qt[d] = T + 2 * t * F + t * t * g;
            {
                const r = (fn[d] + Qt[d]) / 2,
                    c = Ne((fn[d] - Qt[d]) / 2, vn[d]);
                Vt[d] = Ze(H(0, e >= Tt ? r + c : r - c))
            }
            return d
        }

        function Ln(e, o, f) {
            ne = 0, Me = [];
            const z = e._,
                p = z.F,
                g = z.up,
                F = o.root.y,
                T = p.vec(ue(1, 0, 0)),
                m = p.vec(ue(0, 1, 0)),
                d = p.vec(ue(0, 0, 1)),
                R = [T, m, d],
                M = (U, X) => R[0][U] * R[0][X] + R[1][U] * R[1][X] + R[2][U] * R[2][X],
                w = [M("x", "x"), M("x", "y"), M("x", "z"), M("y", "y"), M("y", "z"), M("z", "z")],
                O = (U, X, A, Z) => {
                    const W = A * A;
                    return sn(U, X, w[0] * W, w[1] * W, w[2] * W, w[3] * W, w[4] * W, w[5] * W, Z)
                },
                B = (U, X, A) => Me.push({
                    part: U,
                    a: X,
                    b: ne - 1,
                    rim: A
                });
            let re = 0;
            const j = U => {
                B($, U, re++ ? 0 : 2)
            };
            let P = ne;
            const D = Ge(Math.pow(28 / H(z.sl, 8), .25), .93, 1.13),
                t = ke.body,
                i = Ae(...t.pelvis, g) * D,
                r = Ae(...t.mid, g) * D,
                c = Ae(...t.chest, g) * D,
                b = Ae(...t.neck, g),
                y = f ? 10 : 5,
                a = f ? 8 : 3;
            for (let U = 0; U <= y; U++) {
                const X = U / y,
                    A = (1 - X) * (1 - X) * i + 2 * X * (1 - X) * r + X * X * c;
                O($e, Yt(e.pelvis, z.mid, e.chest, X), A, F)
            }
            for (let U = 1; U <= a; U++) {
                const X = U / a;
                O($e, Yt(e.chest, z.neckCtl, e.head, X), Ae(c, b, Ze(X)), F)
            }
            B($e, P, 0), z.chestAt = P + y, ["legFL", "legFR", "legBL", "legBR"].forEach((U, X) => {
                const A = e[U],
                    Z = ht(A.hip, A._front ? e.chest : e.pelvis, .22);
                P = ne;
                const W = ue(A.knee.x * 1.7 - (A.hip.x + A.paw.x) * .35, A.knee.y * 1.7 - (A.hip.y + A.paw.y) * .35, A.knee.z * 1.7 - (A.hip.z + A.paw.z) * .35),
                    h = A._front ? t.front[0] : Ae(...t.back[0], g),
                    C = A._front ? t.front[1] : Ae(...t.back[1], g),
                    J = t.paw,
                    le = f ? 8 : 4;
                for (let dt = 0; dt <= le; dt++) {
                    const zt = dt / le;
                    O(1 + X, Yt(Z, W, A.paw, zt), (1 - zt) * (1 - zt) * h + 2 * zt * (1 - zt) * C + zt * zt * J, F)
                }
                const be = p.vec(A.dir),
                    qe = t.foot[0] ** 2,
                    xe = t.foot[1] ** 2 - qe,
                    Ft = ot(At(ue(0, 1, 0), A.dir), ue(1, 0, 0)),
                    _ = p.vec(Ft),
                    Ke = t.foot[2] ** 2 - qe;
                sn(1 + X, A.foot, w[0] * qe + be.x * be.x * xe + _.x * _.x * Ke, w[1] * qe + be.x * be.y * xe + _.x * _.y * Ke, w[2] * qe + be.x * be.z * xe + _.x * _.z * Ke, w[3] * qe + be.y * be.y * xe + _.y * _.y * Ke, w[4] * qe + be.y * be.z * xe + _.y * _.z * Ke, w[5] * qe + be.z * be.z * xe + _.z * _.z * Ke, F), B(1 + X, P, 1)
            }), P = ne;
            const x = Ee.tailN;
            for (let U = 0; U <= x; U++)
                if (O(st, e.tail[U], z.tr(U)), f && U < x) {
                    const X = e.tail[H(0, U - 1)],
                        A = e.tail[U],
                        Z = e.tail[U + 1],
                        W = e.tail[ee(x, U + 2)];
                    O(st, ue((9 * (A.x + Z.x) - X.x - W.x) / 16, (9 * (A.y + Z.y) - X.y - W.y) / 16, (9 * (A.z + Z.z) - X.z - W.z) / 16), z.tr(U + .5))
                } B(st, P, 1);
            const u = e.headAxes,
                k = Ee.skull,
                E = u.x,
                V = u.y,
                se = u.z,
                fe = (U, X, A, Z, W, h, C, J) => {
                    const le = h * h,
                        be = C * C,
                        qe = J * J;
                    return sn(U, X, A.x * A.x * le + Z.x * Z.x * be + W.x * W.x * qe, A.x * A.y * le + Z.x * Z.y * be + W.x * W.y * qe, A.x * A.z * le + Z.x * Z.z * be + W.x * W.z * qe, A.y * A.y * le + Z.y * Z.y * be + W.y * W.y * qe, A.y * A.z * le + Z.y * Z.z * be + W.y * W.z * qe, A.z * A.z * le + Z.z * Z.z * be + W.z * W.z * qe)
                };
            if (P = ne, fe($, e.head, E, V, se, k[0], k[1], k[2]), ke.skull)
                for (const U of ke.skull(o, rn)) {
                    j(P), P = ne;
                    for (const X of U) fe($, z.hp(X.x, X.y, X.z), E, V, se, ...X.r)
                }
            if (j(P), ke.lumps)
                for (const U of ke.lumps(e, o, rn)) {
                    P = ne;
                    for (const X of U) O($e, X.p, X.r, X.free ? null : F);
                    B($e, P, 0)
                } [
                    [Tt, 1, o.earL],
                    [mt, -1, o.earR]
                ].forEach(([U, X, A]) => {
                    P = ne;
                    const Z = ke.ears && ke.ears(X, A, f, rn),
                        W = Z ? Z.length : f ? 12 : 6;
                    for (let h = 0; h < W; h++) {
                        const C = h / (W - 1),
                            J = Re.H * (.4 * C + .6 * C * C),
                            le = Z ? Z[h] : me(X, A, J),
                            be = q(le.a),
                            qe = S(le.a),
                            xe = q(le.b),
                            Ft = S(le.b),
                            _ = (Ke, dt, zt) => {
                                const Ct = dt * be - zt * qe,
                                    vt = dt * qe + zt * be,
                                    je = Ke * xe - Ct * Ft,
                                    Y = Ke * Ft + Ct * xe;
                                return ue(E.x * je + V.x * Y + se.x * vt, E.y * je + V.y * Y + se.y * vt, E.z * je + V.z * Y + se.z * vt)
                            };
                        fe(U, z.hp(le.x, le.y, le.z), _(1, 0, 0), _(0, 1, 0), _(0, 0, 1), le.hw, Z ? le.hh : 1 + .03 * J, le.th)
                    }
                    B(U, P, 3), !(Z && ke.earLoose) && (P = ne - 1, fe($, e.head, E, V, se, k[0] * .995, k[1] * .995, k[2] * .995), B(U, P, 0))
                })
        }

        function Fn(e) {
            for (let o = 0; o < ne; o++) {
                const f = Se[o],
                    z = yt[o],
                    p = at[o],
                    g = K[o],
                    F = Pe[o],
                    T = o * Te;
                for (let m = 0; m < Te; m += e) {
                    const d = n[m],
                        R = s[m],
                        M = f * d + z * R,
                        w = z * d + p * R,
                        O = Ze(M * d + w * R);
                    v[T + m] = g + M / O, L[T + m] = F + w / O, N[T + m] = g * d + F * R + O
                }
            }
        }

        function un(e, o, f) {
            let z = -1e9;
            for (let p = 0; p < ne; p++) {
                if (f >> Le[p] & 1) continue;
                const g = e - K[p],
                    F = o - Pe[p];
                if (g * g + F * F > ft[p]) continue;
                const T = 1 - (g * g * xt[p] + 2 * g * F * dn[p] + F * F * ut[p]);
                if (T <= 0) continue;
                const m = pt[p] + jt[p] * g + Lt[p] * F + Ze(T * Rt[p]);
                m > z && (z = m)
            }
            return z
        }

        function In(e, o, f) {
            const z = Ge(o.shadow.alpha, 0, 1) * .16;
            if (z <= .002) return;
            const p = o.shadow.scale == null ? 1 : o.shadow.scale,
                g = f ? 11 : 8,
                F = o.root.x,
                T = o.root.z,
                m = 4;
            e.save(), e.transform(1, 0, 0, l, 0, 0);
            for (let d = 0; d < ne; d++) {
                const R = d * Te,
                    M = F + (Jt[d] - F) * p,
                    w = T + (zn[d] - T) * p,
                    O = fn[d] * p * p,
                    B = vn[d] * p * p,
                    re = Qt[d] * p * p;
                for (let j = 0; j < Te; j += m) {
                    const P = n[j],
                        D = s[j],
                        t = O * P + B * D,
                        i = B * P + re * D,
                        r = Ze(t * P + i * D);
                    v[R + j] = M + t / r, L[R + j] = w + i / r, N[R + j] = M * P + w * D + r, I[R + j] = r * .95
                }
            }
            e.fillStyle = "rgba(" + rt.shadow + "," + (1 - Math.pow(1 - z, 1 / g)).toFixed(5) + ")";
            for (let d = 0; d < g; d++) {
                const R = Ae(-4.5, 4.5, d / (g - 1));
                e.beginPath();
                for (const M of Me) {
                    const w = M.part >= Tt && M.b > M.a ? M.b - M.a : M.a === M.b ? 1 : M.part === st ? 2 : 1,
                        O = H(M.b, M.a + 1);
                    for (let B = M.a; B < O; B += w) {
                        const re = ee(B + w, M.b),
                            j = B * Te,
                            P = re * Te,
                            D = R * (.55 + H(0, He[B]) / 38),
                            t = R * (.55 + H(0, He[re]) / 38);
                        if (!(D < -Vt[B] && t < -Vt[re])) {
                            for (let i = 0; i < Te; i += m) {
                                const r = n[i],
                                    c = s[i],
                                    b = N[j + i],
                                    y = N[P + i],
                                    a = H(D, -I[j + i]),
                                    x = H(t, -I[P + i]),
                                    u = b + a >= y + x,
                                    k = (u ? j : P) + i,
                                    E = u ? a : x;
                                i ? e.lineTo(v[k] + r * E, L[k] + c * E) : e.moveTo(v[k] + r * E, L[k] + c * E)
                            }
                            e.closePath()
                        }
                    }
                }
                e.fill()
            }
            e.restore()
        }
        const tt = 7,
            Bt = 30;
        let Je = 0,
            oe = 0,
            It = 0,
            Nt = 0,
            ct = 1,
            Kt = 0,
            ie = [],
            bt = null,
            Pt = null,
            en = null,
            Ve = null;

        function Ce(e) {
            let o = 1e9,
                f = 1e9,
                z = -1e9,
                p = -1e9;
            for (let F = 0; F < ne; F++) {
                const T = Ze(Se[F]),
                    m = Ze(at[F]);
                o = ee(o, K[F] - T), z = H(z, K[F] + T), f = ee(f, Pe[F] - m), p = H(p, Pe[F] + m)
            }
            ct = e > 3 ? .55 : Ge(3.2 / e, 1, 1.25), It = Math.floor((o - tt) / ct) * ct, Nt = Math.floor((f - tt) / ct) * ct, Je = Math.ceil((z + tt - It) / ct) + 1, oe = Math.ceil((p + tt - Nt) / ct) + 1;
            const g = Je * oe;
            g > Kt && (Kt = Math.ceil(g * 1.3), ie = Array.from({
                length: 9
            }, () => new Float32Array(Kt)), bt = new Float32Array(Kt), Pt = new Float32Array(Kt), en = new Float32Array(Kt), Ve = new Int32Array(Kt * 2))
        }

        function Mt(e, o, f, z, p, g = 0) {
            const F = o * Te,
                T = f * Te,
                m = I,
                d = Te / 8;
            for (let a = 0; a < Te; a += z) m[a] = H(N[F + a], N[T + a]) - g;
            const R = H(0, Math.floor((-m[Te / 2] - tt - It) / ct)),
                M = ee(Je - 1, Math.ceil((m[0] + tt - It) / ct)),
                w = H(0, Math.floor((-m[Te * 3 / 4] - tt - Nt) / ct)),
                O = ee(oe - 1, Math.ceil((m[Te / 4] + tt - Nt) / ct)),
                B = m[0],
                re = m[d],
                j = m[2 * d],
                P = m[3 * d],
                D = m[4 * d],
                t = m[5 * d],
                i = m[6 * d],
                r = m[7 * d],
                c = (K[o] + K[f]) / 2,
                b = (Pe[o] + Pe[f]) / 2,
                y = H(Ze(H(Se[o], at[o]) * 1 + ge(yt[o])), Ze(H(Se[f], at[f]) + ge(yt[f]))) + Ne(K[o] - K[f], Pe[o] - Pe[f]) / 2 - g;
            for (let a = w; a <= O; a++) {
                const x = Nt + a * ct,
                    u = (x - b) * (x - b);
                for (let k = R; k <= M; k++) {
                    const E = It + k * ct,
                        V = a * Je + k,
                        se = e[V];
                    if (se < -7) continue;
                    const fe = y + (se + p < tt ? se + p : tt);
                    if (fe < 0 || (E - c) * (E - c) + u > fe * fe) continue;
                    const U = (E + x) * Math.SQRT1_2,
                        X = (x - E) * Math.SQRT1_2;
                    let A = E - B,
                        Z = 0,
                        W = U - re;
                    if (W > A && (A = W, Z = d), W = x - j, W > A && (A = W, Z = 2 * d), W = X - P, W > A && (A = W, Z = 3 * d), W = -E - D, W > A && (A = W, Z = 4 * d), W = -U - t, W > A && (A = W, Z = 5 * d), W = -x - i, W > A && (A = W, Z = 6 * d), W = -X - r, W > A && (A = W, Z = 7 * d), A > se + p || A > tt) continue;
                    let h = Z + z;
                    h === Te && (h = 0);
                    let C = E * n[h] + x * s[h] - m[h],
                        J;
                    if (h = Z ? Z - z : Te - z, J = E * n[h] + x * s[h] - m[h], C > A)
                        do J = A, A = C, Z = Z + z === Te ? 0 : Z + z, h = Z + z === Te ? 0 : Z + z, C = E * n[h] + x * s[h] - m[h]; while (C > A);
                    else
                        for (; J > A;) C = A, A = J, Z = Z ? Z - z : Te - z, h = Z ? Z - z : Te - z, J = E * n[h] + x * s[h] - m[h];
                    const le = 2 * A - J - C;
                    if (le > 1e-6 && (A += (C - J) * (C - J) / (8 * le)), p) {
                        const be = H(p - ge(A - se), 0) / p;
                        e[V] = ee(A, se) - be * be * p / 4
                    } else A < se && (e[V] = A)
                }
            }
        }

        function tn(e, o, f) {
            for (; o > 0; o--) {
                const [z, p, g, F] = f || [0, 0, Je - 1, oe - 1];
                for (let T = p; T <= F; T++) {
                    const m = T * Je + z,
                        d = T * Je + g;
                    en[m] = e[m], en[d] = e[d];
                    for (let R = m + 1; R < d; R++) en[R] = (e[R - 1] + 2 * e[R] + e[R + 1]) * .25
                }
                for (let T = p + 1; T < F; T++)
                    for (let m = T * Je + z, d = T * Je + g; m <= d; m++) e[m] = (en[m - Je] + 2 * en[m] + en[m + Je]) * .25
            }
        }

        function xn(e, o, f, z) {
            const p = Je * oe,
                g = [];
            Ve.fill(-1, 0, p * 2);
            const [F, T, m, d] = z || [0, 0, Je - 1, oe - 1];
            for (let R = T; R < d; R++)
                for (let M = R * Je + F, w = R * Je + m; M < w; M++) {
                    const O = (e[M] < o ? 1 : 0) | (e[M + 1] < o ? 2 : 0) | (e[M + Je + 1] < o ? 4 : 0) | (e[M + Je] < o ? 8 : 0);
                    if (O === 0 || O === 15) continue;
                    const B = M * 2,
                        re = (M + 1) * 2 + 1,
                        j = (M + Je) * 2,
                        P = M * 2 + 1;
                    switch (O) {
                        case 1:
                            Ve[P] = B;
                            break;
                        case 2:
                            Ve[B] = re;
                            break;
                        case 3:
                            Ve[P] = re;
                            break;
                        case 4:
                            Ve[re] = j;
                            break;
                        case 6:
                            Ve[B] = j;
                            break;
                        case 7:
                            Ve[P] = j;
                            break;
                        case 8:
                            Ve[j] = P;
                            break;
                        case 9:
                            Ve[j] = B;
                            break;
                        case 11:
                            Ve[j] = re;
                            break;
                        case 12:
                            Ve[re] = P;
                            break;
                        case 13:
                            Ve[re] = B;
                            break;
                        case 14:
                            Ve[B] = P;
                            break;
                        case 5:
                            Ve[P] = B, Ve[re] = j;
                            break;
                        case 10:
                            Ve[B] = re, Ve[j] = P;
                            break
                    }
                }
            for (let R = T * Je * 2, M = ee(p, (d + 1) * Je) * 2; R < M; R++) {
                if (Ve[R] < 0) continue;
                let w = [];
                for (let O = R; O >= 0 && Ve[O] >= 0;) {
                    const B = O >> 1,
                        re = O & 1,
                        j = e[B],
                        P = e[re ? B + Je : B + 1],
                        D = Ge((o - j) / (P - j), 0, 1),
                        t = B % Je,
                        i = (B - t) / Je;
                    w.push(It + (t + (re ? 0 : D)) * ct, Nt + (i + (re ? D : 0)) * ct);
                    const r = Ve[O];
                    Ve[O] = -1, O = r
                }
                if (!(w.length < 12)) {
                    for (let O = 0; O < f; O++) {
                        const B = w.length,
                            re = new Array(B);
                        for (let j = 0; j < B; j++) re[j] = (w[(j - 2 + B) % B] + 2 * w[j] + w[(j + 2) % B]) / 4;
                        w = re
                    }
                    g.push(w)
                }
            }
            return g
        }

        function gn(e, o) {
            e.beginPath();
            for (const f of o) {
                const z = f.length;
                e.moveTo((f[z - 2] + f[0]) / 2, (f[z - 1] + f[1]) / 2);
                for (let p = 0; p < z; p += 2) {
                    const g = (p + 2) % z;
                    e.quadraticCurveTo(f[p], f[p + 1], (f[p] + f[g]) / 2, (f[p + 1] + f[g + 1]) / 2)
                }
                e.closePath()
            }
        }
        const Un = e => {
            let o = 1e9,
                f = 1e9,
                z = -1e9,
                p = -1e9;
            for (let g = 0; g < ne; g++)
                if (Le[g] === e || e >= Tt && Le[g] === $) {
                    const F = We[g] * 1.5 + 4;
                    o = ee(o, K[g] - F), z = H(z, K[g] + F), f = ee(f, Pe[g] - F), p = H(p, Pe[g] + F)
                } return [H(0, Math.floor((o - It) / ct)), H(0, Math.floor((f - Nt) / ct)), ee(Je - 1, Math.ceil((z - It) / ct)), ee(oe - 1, Math.ceil((p - Nt) / ct))]
        };

        function Vn(e, o, f, z) {
            Ce(e);
            const p = Je * oe,
                g = [];
            for (const t of Me) {
                const i = ie[t.part];
                g[t.part] || (g[t.part] = !0, i.fill(Bt, 0, p));
                const r = H(t.b, t.a + 1),
                    c = t.rim === 1 && t.part !== st;
                for (let b = t.a; b < r; b++) Mt(i, b, ee(b + 1, t.b), o, c && b === r - 1 ? 2.5 : 0)
            }
            const F = z.root.y,
                T = f._.up,
                m = (1 - nt(f.pelvis.y - F, 17, 24)) * (1 - nt(ge(z.root.roll), .2, .6));
            if (m > .02) {
                const t = Me.filter(i => i.rim === 1 && i.part !== st).map(i => ({
                    i: i.b,
                    up: H(0, He[i.b] - F - 5)
                }));
                for (let i = 0; i < 4; i++) {
                    for (let r = i + 1; r < 4; r++) Mt(ie[$e], t[i].i, t[r].i, o, 0, 14 * (1 - m) + 1.2 * H(t[i].up, t[r].up));
                    i < 2 && T > .05 && Mt(ie[$e], f._.chestAt, t[i].i, o, 0, 14 * (1 - m * T) + 1.2 * t[i].up)
                }
            }
            const d = .5 + 4.5 * (1 - m),
                R = ie[$e],
                M = (t, i, r) => {
                    const c = r - ge(t - i);
                    return (t < i ? t : i) - (c > 0 ? c * c / r / 4 : 0)
                },
                w = t => Math.round(2 * t * t / (ct * ct));
            for (let t = 1; t <= 4; t++) g[t] && tn(ie[t], w(1.1), Un(t));
            const O = ie[$],
                B = ie[Tt],
                re = ie[mt],
                j = ie[st];
            for (let t = 0; t < p; t++) {
                const i = R[t];
                let r = M(i, O[t], 4);
                for (let c = 1; c <= 4; c++) {
                    const b = M(i, ie[c][t], d);
                    b < r && (r = b)
                }
                bt[t] = ee(r, M(O[t], ee(B[t], re[t]), ke.earMelt))
            }
            Pt.set(bt.subarray(0, p)), tn(bt, w(1.7));
            const P = et(f.earL.tip),
                D = et(f.earR.tip);
            for (let t = 0, i = 0; t < oe; t++)
                for (let r = 0; r < Je; r++, i++) {
                    const c = It + r * ct,
                        b = Nt + t * ct,
                        y = (c - P.x) * (c - P.x) + (b - P.y) * (b - P.y),
                        a = (c - D.x) * (c - D.x) + (b - D.y) * (b - D.y),
                        x = y < a ? y : a;
                    x < 144 && (bt[i] = Ae(Pt[i], bt[i], nt(Ze(x), 4, 12))), bt[i] = M(bt[i], j[i], 5)
                }
            tn(bt, 1)
        }

        function Ut(e, o, f) {
            const z = H(.85, 1 / o);
            e.fillStyle = Oe.rim, e.beginPath();
            for (const p of Me) {
                if (!p.rim) continue;
                const g = p.rim,
                    F = 1 << p.part,
                    T = g === 1 ? F : g === 2 ? F | 1 << Tt | 1 << mt : F | 1 << $,
                    m = g === 3 ? 5 : g === 2 ? .8 : .6,
                    d = g === 3 ? 14 : g === 2 ? 5 : 3.6,
                    R = g === 3 ? et((p.part === Tt ? f.earL : f.earR).tip) : null;
                for (const M of xn(ie[p.part], 0, 3, Un(p.part))) {
                    const w = M.length / 2;
                    let O = new Float32Array(w),
                        B = new Float32Array(w),
                        re = new Float32Array(w),
                        j = !1;
                    for (let i = 0; i < w; i++) {
                        const r = (i - 2 + w) % w,
                            c = (i + 2) % w,
                            b = M[c * 2] - M[r * 2],
                            y = M[c * 2 + 1] - M[r * 2 + 1],
                            a = Ne(b, y) || 1;
                        B[i] = y / a, re[i] = -b / a;
                        const x = M[i * 2],
                            u = M[i * 2 + 1];
                        let k = 0,
                            E = 0;
                        for (let fe = p.a; fe <= p.b; fe++) {
                            const U = x - K[fe],
                                X = u - Pe[fe],
                                A = Ze(U * U + X * X) - We[fe];
                            if (A > 12) continue;
                            const Z = A > 0 ? Math.exp(-A / 1.5) : 1;
                            k += Z * (pt[fe] + jt[fe] * U + Lt[fe] * X), E += Z
                        }
                        if (E < 1e-9) continue;
                        k /= E;
                        const V = un(x + B[i] * .6, u + re[i] * .6, T),
                            se = -bt[Ge(Math.round((u - Nt) / ct), 0, oe - 1) * Je + Ge(Math.round((x - It) / ct), 0, Je - 1)];
                        V > -1e8 && V < k + .4 && (O[i] = nt(k - V, m, d) * nt(se, .8, 2.6) * (R ? 1 - nt(Ne(x - R.x, u - R.y), 7, 15) : 1), O[i] > 0 && (j = !0))
                    }
                    if (!j) continue;
                    const P = H(1, Math.round(2.6 / ct)),
                        D = i => {
                            const r = new Float32Array(w);
                            for (let c = 0; c < w; c++) {
                                let b = O[c];
                                for (let y = -P; y <= P; y++) b = i(b, O[(c + y + w) % w]);
                                r[c] = b
                            }
                            O = r
                        };
                    D(H), D(ee), D(ee), D(H);
                    for (let i = 0; i < 2; i++) {
                        const r = new Float32Array(w);
                        for (let c = 0; c < w; c++) {
                            let b = 0;
                            for (let y = -P; y <= P; y++) b += O[(c + y + w) % w];
                            r[c] = b / (2 * P + 1)
                        }
                        O = r
                    }
                    let t = 0;
                    for (; t < w && O[t] > .04;) t++;
                    t === w && (t = 0);
                    for (let i = 0; i < w;) {
                        if (O[(t + i) % w] <= .04) {
                            i++;
                            continue
                        }
                        let r = i,
                            c = 0,
                            b = 0;
                        for (; r < w && O[(t + r) % w] > .04;) {
                            const y = (t + r) % w,
                                a = (y + 1) % w;
                            c += Ne(M[a * 2] - M[y * 2], M[a * 2 + 1] - M[y * 2 + 1]), b = H(b, O[y]), r++
                        }
                        if (c > 9 && b > .45) {
                            for (let y = i; y < r; y++) {
                                const a = (t + y) % w;
                                y === i ? e.moveTo(M[a * 2], M[a * 2 + 1]) : e.lineTo(M[a * 2], M[a * 2 + 1])
                            }
                            for (let y = r - 1; y >= i; y--) {
                                const a = (t + y) % w,
                                    x = O[a] * z;
                                e.lineTo(M[a * 2] - B[a] * x, M[a * 2 + 1] - re[a] * x)
                            }
                            e.closePath()
                        }
                        i = r
                    }
                }
            }
            e.fill()
        }

        function Rn(e, o, f, z, p, g = 1) {
            let F = [],
                T = !1;
            const m = w => {
                    const O = o(w),
                        B = et(O.p);
                    return {
                        k: w,
                        s: O,
                        q: B,
                        no: O.n.y * l + O.n.z * ve < -.12 ? 1 : un(B.x, B.y, 0) > B.depth + p ? 2 : 0
                    }
                },
                d = (w, O) => {
                    let B = w,
                        re = O;
                    for (let j = 0; j < 4; j++) {
                        const P = m((B.k + re.k) / 2);
                        P.no ? re = P : B = P
                    }
                    return {
                        p: B,
                        cut: re.no === 2
                    }
                },
                R = w => {
                    const O = F.length;
                    if (O < 2) {
                        F = [];
                        return
                    }
                    const B = [0];
                    for (let D = 1; D < O; D++) B.push(B[D - 1] + Ne(F[D].q.x - F[D - 1].q.x, F[D].q.y - F[D - 1].q.y));
                    const re = B[O - 1],
                        j = nt(re, f * 1.4, f * 4),
                        P = f * 4;
                    if (j > .05) {
                        const D = [],
                            t = [];
                        F.forEach((r, c) => {
                            let b = f * j * (g ? Math.pow(H(0, 1 - r.k * r.k), .6) : 1);
                            g && T && (b *= Ze(ee(1, B[c] / P))), g && w && (b *= Ze(ee(1, (re - B[c]) / P))), D.push(et(Ie(r.s.p, r.s.t, b))), t.push(et(Ie(r.s.p, r.s.t, -b)))
                        });
                        const i = r => {
                            for (let c = 1; c < O; c++) e.quadraticCurveTo(r[c - 1].x, r[c - 1].y, (r[c - 1].x + r[c].x) / 2, (r[c - 1].y + r[c].y) / 2);
                            e.lineTo(r[O - 1].x, r[O - 1].y)
                        };
                        e.moveTo(D[0].x, D[0].y), i(D), t.reverse(), e.lineTo(t[0].x, t[0].y), i(t), e.closePath()
                    }
                    F = []
                };
            let M = null;
            for (let w = 0; w <= z; w++) {
                const O = m(w / z * 2 - 1);
                if (O.no) {
                    if (M && !M.no) {
                        const B = d(M, O);
                        B.p !== M && F.push(B.p), R(B.cut)
                    }
                } else {
                    if (M && M.no) {
                        const B = d(O, M);
                        T = B.cut, B.p !== O && F.push(B.p)
                    } else M || (T = !1);
                    F.push(O)
                }
                M = O
            }
            R(!1)
        }

        function Yn(e, o, f, z) {
            const p = o._,
                g = p.F,
                F = z ? 28 : 16;
            e.fillStyle = Oe.stripe, e.beginPath();
            const T = (y, a, x, u, k) => {
                    const E = ot(Ie(x, a, -Dt(x, a)), ue(0, 1, 0)),
                        V = At(a, E);
                    return se => {
                        const fe = se * k,
                            U = Ie(ue(E.x * q(fe), E.y * q(fe), E.z * q(fe)), V, S(fe));
                        return {
                            p: Ie(y, U, u),
                            n: U,
                            t: a
                        }
                    }
                },
                m = (y, a, x, u) => ot(he(Yt(y, a, x, ee(1, u + .05)), Yt(y, a, x, H(0, u - .05))), ue(0, 0, 1)),
                d = p.up,
                R = Ge(Math.pow(28 / H(p.sl, 8), .25), .93, 1.13),
                M = Ae(14.8, 19, d) * R,
                w = Ae(14.4, 19, d) * R,
                O = Ae(14.6, 16.4, d) * R;
            [
                [-.02, 1.5, 1.9],
                [.24, 1.95, 2.1],
                [.49, 1.5, 2.1],
                [.74, 1.95, 2.1],
                [.98, 1.45, 1.9]
            ].forEach(([y, a, x]) => {
                const u = Yt(o.pelvis, p.mid, o.chest, y),
                    k = (1 - y) * (1 - y) * M + 2 * y * (1 - y) * w + y * y * O;
                Rn(e, T(u, m(o.pelvis, p.mid, o.chest, Ge(y, 0, 1)), p.back, k, a), x, F, 4)
            });
            for (const y of ["legFL", "legFR", "legBL", "legBR"]) {
                const a = o[y],
                    x = ht(a.hip, a._front ? o.chest : o.pelvis, .22),
                    u = g.dir(ue(a._side, 0, .35)),
                    k = ue(a.knee.x * 1.7 - (a.hip.x + a.paw.x) * .35, a.knee.y * 1.7 - (a.hip.y + a.paw.y) * .35, a.knee.z * 1.7 - (a.hip.z + a.paw.z) * .35),
                    E = a._front ? 7.4 : Ae(8.6, 12, d),
                    V = a._front ? 6.4 : Ae(7.2, 9.5, d);
                for (const se of [.56, .86]) Rn(e, T(Yt(x, k, a.paw, se), m(x, k, a.paw, se), u, (1 - se) * (1 - se) * E + 2 * se * (1 - se) * V + se * se * 5.1, 1.35), 1.35, 10, 2.5)
            }
            const B = o.tail,
                re = Ee.tailN;
            for (const y of [2.5, 4.7, 6.9, 9.1]) {
                const a = Math.floor(y),
                    x = ht(B[a], B[a + 1], y - a),
                    u = ot(he(B[a + 1], B[a]), ue(0, 1, 0)),
                    k = ue(0, l, ve);
                Rn(e, T(x, u, k, p.tr(y), 1.75), 1.25, 10, 2, 0)
            }
            e.fill();
            {
                const y = (x, u) => un(x.x, x.y, 1 << st) < u + 1,
                    a = et(B[re]);
                if (y(a, a.depth)) {
                    e.beginPath();
                    for (const x of [10.9, 11.4, 12]) {
                        const u = ee(re - 1, Math.floor(x)),
                            k = et(ht(B[u], B[u + 1], x - u));
                        e.moveTo(k.x + 3.2, k.y), e.arc(k.x, k.y, p.tr(x) + .9, 0, ze)
                    }
                    e.fill()
                }
            }
            const j = Ee.skull,
                P = p.hp,
                D = o.headAxes,
                t = [ot(D.x), ot(D.y), ot(D.z)],
                i = (y, a) => {
                    const x = j[0] * S(y),
                        u = j[1] * q(y) * S(a),
                        k = j[2] * q(y) * q(a),
                        E = x / j[0] ** 2,
                        V = u / j[1] ** 2,
                        se = k / j[2] ** 2;
                    return {
                        p: P(x, u, k),
                        n: ot(Ie(Ie(ue(t[0].x * E, t[0].y * E, t[0].z * E), t[1], V), t[2], se))
                    }
                },
                r = (y, a, x, u, k, E) => Rn(e, V => {
                    const se = (V + 1) / 2,
                        fe = i(Ae(y, x, se), Ae(a, u, se)),
                        U = i(Ae(y, x, se + .03), Ae(a, u, se + .03));
                    return {
                        p: fe.p,
                        n: fe.n,
                        t: ot(At(he(U.p, fe.p), fe.n))
                    }
                }, k, E, 1.2),
                c = 1 - Ge(f.spinner.alpha || 0, 0, 1),
                b = e.globalAlpha;
            e.beginPath();
            for (const y of [1, -1]) r(y * .98, .02, y * 1.5, -.25, 1.25, 8), r(y * .94, -.42, y * 1.42, -.95, 1.2, 8), r(y * .36, 1.85, y * .42, 2.75, 1.5, 10);
            if (r(0, 1.75, 0, 2.95, 1.7, 12), e.fill(), c > .01) {
                e.globalAlpha = b * c, e.beginPath(), r(0, .62, 0, 1.6, 1.7, 12);
                for (const y of [1, -1]) r(y * .27, .68, y * .3, 1.5, 1.5, 12);
                e.fill(), e.globalAlpha = b
            }
        }

        function En(e, o, f, z = .3) {
            const p = Ee.skull,
                g = e._.hp,
                F = e.headAxes,
                T = S(o) * q(f),
                m = S(f),
                d = q(o) * q(f),
                R = 1 / Ze((T / p[0]) ** 2 + (m / p[1]) ** 2 + (d / p[2]) ** 2),
                M = T * R,
                w = m * R,
                O = d * R;
            let B = ot(ue(M / p[0] ** 2, w / p[1] ** 2, O / p[2] ** 2));
            const re = ot(ue(B.z, 0, -B.x), ue(1, 0, 0)),
                j = At(B, re);
            return (P, D) => {
                let t = M + re.x * P + j.x * D,
                    i = w + re.y * P + j.y * D,
                    r = O + re.z * P + j.z * D;
                const c = 1 / Ze((t / p[0]) ** 2 + (i / p[1]) ** 2 + (r / p[2]) ** 2);
                t *= c, i *= c, r *= c;
                const b = t / p[0] ** 2,
                    y = i / p[1] ** 2,
                    a = r / p[2] ** 2,
                    x = Ne(b, y, a),
                    u = F.x.y * b + F.y.y * y + F.z.y * a,
                    k = F.x.z * b + F.y.z * y + F.z.z * a,
                    E = g(t, i, r),
                    V = (u * l + k * ve) / x / ke.head,
                    se = E.x,
                    fe = E.z * l - E.y * ve,
                    U = E.z * ve + E.y * l;
                return {
                    u: se,
                    v: fe,
                    f: V,
                    ok: V > .06 && un(se, fe, 1 << $) < U + z
                }
            }
        }

        function Xn(e, o, f, z, p) {
            const g = o.length;
            let F = 0,
                T = 0;
            for (const m of o) m.ok && (F += m.f, T++);
            if (!(T < 2)) {
                if (e.lineWidth = H(p, z * (.45 + .55 * Ge(F / T * 1.15, 0, 1))), e.beginPath(), f && T === g) o.forEach((m, d) => d ? e.lineTo(m.u, m.v) : e.moveTo(m.u, m.v)), e.closePath();
                else {
                    let m = 0;
                    if (f)
                        for (; o[m].ok;) m++;
                    let d = !1;
                    for (let R = 0; R < g; R++) {
                        const M = o[(m + R) % g];
                        M.ok ? (d ? e.lineTo(M.u, M.v) : e.moveTo(M.u, M.v), d = !0) : d = !1
                    }
                }
                e.stroke()
            }
        }

        function Mn(e, o, f, z, p) {
            const g = f.eyes,
                F = Ee.eyeAz,
                T = .95 / z;
            ke.faceUnder && (e.save(), ke.faceUnder(e, o, f, rn, {
                hi: p,
                minW: T,
                coat: Oe
            }), e.restore()), e.lineCap = "round", e.lineJoin = "round";
            const m = e.globalAlpha,
                d = Ge(g.open, 0, 1.25),
                R = Ge(g.happy || 0, 0, 1),
                M = Ge(g.dizzy || 0, 0, 1);
            if (ke.eyes)
                for (const re of [1, -1]) {
                    const j = En(o, re * F + Ge(g.lookX || 0, -1, 1) * .09, Ee.eyeEl + Ge(g.lookY || 0, -1, 1) * .09),
                        P = nt(j(0, 0).f, .08, .26);
                    if (P <= 0) continue;
                    e.globalAlpha = m * P;
                    const D = [],
                        t = H(R, 1 - nt(d, .3, .55));
                    if (e.strokeStyle = M > .5 || t > .5 ? Oe.lid : Oe.eye, M > .5) {
                        const u = p ? 44 : 30,
                            k = (g.phase || 0) * re,
                            E = Ee.eyeR + .5;
                        for (let V = 0; V <= u; V++) {
                            const se = V / u,
                                fe = se * ze * 2.15 + k,
                                U = E * (.06 + .94 * se);
                            D.push(j(q(fe) * U * re, S(fe) * U))
                        }
                        Xn(e, D, !1, Ee.eyeW * .92, T);
                        continue
                    }
                    const i = Ee.eyeR * Ae(1, .75, M * 2),
                        r = p ? 40 : 26,
                        c = ee(d, 1);
                    let b = c > .12 ? Ae(.3, 1, (c - .12) / .88) : Ae(-.5, .3, c / .12),
                        y = Ae(-.5, -1, ee(1, c / .3));
                    const a = .16 * nt(c, 0, .3) * (1 - nt(c, .45, .95)) * (1 - R) * re;
                    d > 1 && (b = d, y = -d), b = Ae(b, .62, R), y = Ae(y, .62, R);
                    const x = Ae(Ae(1.2, 0, c), -2, R);
                    for (let u = 0; u < r; u++) {
                        const k = u / r * ze,
                            E = S(k);
                        D.push(j(q(k) * i * Ae(1, 1.04, H(R, 1 - c)), x + i * ((E > 0 ? b * E : -y * E) - (E > 0 ? a * q(k) * E : 0))))
                    }
                    if (Oe.pupil && t <= .5) {
                        const u = D.filter(k => k.ok);
                        u.length > 5 && (e.fillStyle = Oe.pupil, e.beginPath(), u.forEach((k, E) => E ? e.lineTo(k.u, k.v) : e.moveTo(k.u, k.v)), e.closePath(), e.fill())
                    }
                    Xn(e, D, !0, Ee.eyeW * Ae(1, 1.12, R), T)
                }
            e.globalAlpha = m;
            const w = Ge(f.mouth && f.mouth.open || 0, 0, 1.15);
            if (ke.face && (e.save(), ke.face(e, o, f, rn, {
                    hi: p,
                    minW: T,
                    coat: Oe
                }), e.restore()), ke.mouth && w > .03) {
                const re = En(o, 0, -.3, .6),
                    j = nt(re(0, 0).f, .06, .24),
                    P = Ae(2.8, 8, Math.sqrt(ee(1, w))),
                    D = 12.5 * w,
                    t = (y, a) => {
                        const x = y.map(u => re(u[0], u[1])).filter(u => u.ok);
                        x.length < 3 || (e.fillStyle = a, e.beginPath(), x.forEach((u, k) => k ? e.lineTo(u.u, u.v) : e.moveTo(u.u, u.v)), e.closePath(), e.fill())
                    },
                    i = 3.2,
                    r = (y, a) => {
                        const x = S(y);
                        return [q(y) * P * a * (x < 0 ? 1 - .1 * x * x : 1), i - 1.6 * w + x * (x > 0 ? 2.2 * w : D) * a]
                    },
                    c = p ? 36 : 22,
                    b = Array.from({
                        length: c
                    }, (y, a) => a / c * ze);
                if (j > 0) {
                    if (e.globalAlpha = m * j, t(b.map(y => r(y, 1)), Oe.mouth), t(b.map(y => {
                            const a = S(y),
                                x = i - 1.6 * w - D * .72 + a * D * (a > 0 ? .26 : .2);
                            return [q(y) * P * .62, x]
                        }), "#F2878C"), w > .35)
                        for (const y of [1, -1]) t([
                            [y * P * .74, i - .5 * w],
                            [y * P * .34, i + .3 * w],
                            [y * P * .52, i - 4.2 * w]
                        ], "#FFFFFF");
                    e.globalAlpha = m
                }
            }
            const O = f.spinner,
                B = Ge(O.alpha || 0, 0, 1) * nt(o.headAxes.z.y * l + o.headAxes.z.z * ve, -.5, -.15);
            if (B > .01) {
                const re = En(o, 0, Ee.spinEl, 5),
                    j = Ee.spinR,
                    P = (Ee.spokeL - Ee.spokeW) / 2,
                    D = Ee.spokeW / 2,
                    t = ((O.phase || 0) % 1 + 1) % 1;
                for (let i = 0; i < 8; i++) {
                    const r = i / 8 * ze,
                        c = S(r),
                        b = q(r),
                        y = (V, se) => re(-(c * V) - b * se, b * V - c * se),
                        a = y(j, 0),
                        x = a.ok ? nt(a.f, .16, .42) : 0;
                    if (x < .02) continue;
                    const u = ((t - i / 8) % 1 + 1) % 1,
                        k = nt(u, .12, .98),
                        E = [0, 1, 2].map(V => Math.round(Ae(Oe.spin[0][V], Oe.spin[1][V], k)));
                    e.fillStyle = "rgba(" + E + "," + B * x + ")", e.beginPath();
                    for (let V = 0; V < 14; V++) {
                        const se = V < 7 ? 1 : -1,
                            fe = V % 7 / 6 * ye - ye / 2 + (se < 0 ? ye : 0),
                            U = y(j + se * P + q(fe) * D, S(fe) * D);
                        V ? e.lineTo(U.u, U.v) : e.moveTo(U.u, U.v)
                    }
                    e.closePath(), e.fill()
                }
            }
        }

        function Ot(e, o, f, z, p, g) {
            e.lineJoin = e.lineCap = "round", e.strokeStyle = rt.sticker, e.lineWidth = (z ? p : 0) + 2.6, o(), e.stroke(), f && (e.fillStyle = f, o(), e.fill()), z && (e.strokeStyle = z, e.lineWidth = p, o(), e.stroke())
        }
        const Ht = {
                M: [10.6, [
                    [.2, 10.3],
                    [.9, .1],
                    [4.7, 6.6],
                    [8.5, -.3],
                    [9.5, 10]
                ]],
                E: [6.6, [
                        [6.3, .2],
                        [.5, 0],
                        [0, 9.8],
                        [6.6, 10.1]
                    ],
                    [
                        [-.3, 5.1],
                        [5.3, 4.6]
                    ]
                ],
                O: [9.4, [
                    [5.4, -.2],
                    [1.5, .9],
                    [-.1, 5.2],
                    [1.8, 9.4],
                    [5.2, 10.1],
                    [8.8, 8],
                    [9.3, 4],
                    [7.3, .6],
                    [4, .1]
                ]],
                W: [12, [
                    [0, -.2],
                    [2.8, 10.1],
                    [6, 2.6],
                    [8.9, 9.8],
                    [12.1, -.6]
                ]],
                "!": [1.2, [
                        [.9, -.9],
                        [.4, 6.3]
                    ],
                    [
                        [.1, 9.7],
                        [.4, 10]
                    ]
                ]
            },
            Cn = [
                [-7, .7],
                [4, -.8],
                [-3, .5],
                [6, -.3],
                [9, -.9]
            ],
            Gt = e => {
                const o = Math.sin(e * 127.1 + 3.7) * 43758.5453;
                return (o - Math.floor(o)) * 2 - 1
            };

        function kn(e, o, f) {
            const z = o.length,
                p = [],
                g = [];
            o.forEach((F, T) => {
                const m = o[H(0, T - 1)],
                    d = o[ee(z - 1, T + 1)],
                    R = Ne(d[0] - m[0], d[1] - m[1]) || 1,
                    M = f(T / (z - 1)) / 2,
                    w = -(d[1] - m[1]) / R * M,
                    O = (d[0] - m[0]) / R * M;
                p.push([F[0] + w, F[1] + O]), g.push([F[0] - w, F[1] - O])
            }), e.beginPath(), p.concat(g.reverse()).forEach((F, T) => T ? e.lineTo(F[0], F[1]) : e.moveTo(F[0], F[1])), e.closePath(), e.fill();
            for (const [F, T] of [
                    [o[0], 0],
                    [o[z - 1], 1]
                ]) e.beginPath(), e.arc(F[0], F[1], f(T) / 2, 0, ze), e.fill()
        }

        function qn(e, o, f, z, p) {
            const g = f.loud == null ? 1 : Ge(f.loud, 0, 1),
                F = Ge(f.meow, 0, 1),
                T = ke.word + (g > .5 ? "!" : ""),
                m = 3.1,
                d = (f.boil || 0) * 31,
                R = Ae(.72, 1, g) * Ae(.35, 1, F),
                M = [...T].reduce((a, x) => a + Ht[x][0] + m, -m),
                w = (M / 2 + 10.5) * R,
                O = 13.6 * R,
                B = et(o.head),
                re = Ge(o.headAxes.z.x / ke.head * 1.5, -1, 1);
            let j = B.x + re * 24,
                P = B.y - 53.5 - 4 * g - (ke.bubble || 0);
            z.view && (j = Ge(j, z.view[0] + w + 5, z.view[2] - w - 5), P = Ge(P, z.view[1] + O + 4.5, z.view[3]));
            const D = (a, x, u, k, E, V, se) => {
                    const fe = q(E),
                        U = S(E),
                        X = 1 + se * (S(2 * E + V) * .5 + S(3 * E + V * 1.7) * .35 + S(5 * E + V * 2.3) * .18),
                        A = u > 9 * R ? .86 : 1;
                    return [a + Math.sign(fe) * Math.pow(ge(fe), A) * u * X, x + Math.sign(U) * Math.pow(ge(U), A) * k * X]
                },
                t = (a, x, u, k, E, V, se, fe) => {
                    const U = W => D(a, x, u, k, W, E, V),
                        X = u > 9 * R ? 64 : 24,
                        A = -2.2;
                    e.fillStyle = "#FFFFFF", e.beginPath();
                    for (let W = 0; W < X; W++) {
                        const h = U(A + W / X * ze);
                        W ? e.lineTo(h[0], h[1]) : e.moveTo(h[0], h[1])
                    }
                    e.closePath(), e.fill();
                    const Z = [];
                    for (let W = 0; W <= X; W++) {
                        const h = W / X,
                            C = A + h * (ze + se),
                            J = U(C),
                            le = 1 + V * 1.5 * (nt(h, .8, 1) - nt(1 - h, .86, 1) * .5);
                        Z.push([a + (J[0] - a) * le, x + (J[1] - x) * le])
                    }
                    u < 9 * R && (e.strokeStyle = "#FFFFFF", e.lineWidth = fe + 3 * R, e.stroke()), e.fillStyle = rt.ink, kn(e, Z, W => fe * (.8 + .3 * S(W * 9 + E) * S(W * 4 + 1)) * (.45 + .55 * nt(ee(W, 1 - W), 0, .09)))
                };
            e.globalAlpha = p * nt(F, .05, .4), e.lineJoin = e.lineCap = "round";
            const i = B.x + re * 5,
                r = j + Ge((i - j) * .55, -w * .62, w * .62),
                c = O * Math.sqrt(1 - Math.pow((r - j) / w, 2)) + 1.2 * R,
                b = Ge(i - r, -8, 8) * R;
            t(r + b * .35, P + c + 4.6 * R, 3.9 * R, 3 * R, 1.3 + d, .1, .4, 1.7 * R), t(r + b, P + c + 11.2 * R, 2.2 * R, 1.8 * R, 4.1 + d, .1, .4, 1.4 * R), t(j, P, w, O, .6 + d * .4, .045, .3, 3 * R), e.strokeStyle = rt.ink;
            let y = j - M / 2 * R;
            [...T].forEach((a, x) => {
                const [u, ...k] = Ht[a], E = Cn[x % Cn.length], V = (E[0] + 1.6 * Gt(x + d)) * ye / 180, se = q(V), fe = S(V);
                k.forEach((U, X) => {
                    const A = U.map(([Z, W], h) => {
                        const C = x * 40 + X * 9 + h + d,
                            J = (Z - u / 2 + Gt(C) * .32) * R,
                            le = (W - 5 + Gt(C + .5) * .32) * R;
                        return [y + u / 2 * R + J * se - le * fe, P + E[1] * R + J * fe + le * se]
                    });
                    e.lineWidth = (2.45 + .35 * Gt(x * 3 + X)) * R, e.beginPath(), e.moveTo(A[0][0], A[0][1]);
                    for (let Z = 1; Z < A.length; Z++) {
                        const W = A[Z - 1],
                            h = A[Z];
                        if (a === "O") {
                            const C = A[Z + 1];
                            C ? e.quadraticCurveTo(h[0], h[1], (h[0] + C[0]) / 2, (h[1] + C[1]) / 2) : e.lineTo(h[0], h[1])
                        } else {
                            const C = .045 * Gt(x * 7 + X * 3 + Z);
                            e.quadraticCurveTo((W[0] + h[0]) / 2 - (h[1] - W[1]) * C, (W[1] + h[1]) / 2 + (h[0] - W[0]) * C, h[0], h[1])
                        }
                    }
                    e.stroke()
                }), y += (u + m) * R
            })
        }

        function gt(e, o, f, z) {
            const p = f || {},
                g = o.fx || {},
                F = p.layer;
            if (!((g.zzz || 0) > .01 || (g.hearts || 0) > .01 || (g.stars || 0) > .01 || (g.impactL || 0) > .01 || (g.impactR || 0) > .01 || (g.purr || 0) > .01 || (g.meow || 0) > .01)) return;
            const T = z || yn(o),
                m = ((g.phase || 0) % 1 + 1) % 1,
                d = F !== "back",
                R = F !== "front";
            e.save(), z || (e.translate(p.x || 0, p.y || 0), e.scale(p.scale || 1, p.scale || 1));
            const M = et(T.head),
                w = e.globalAlpha;
            if (g.stars > .01) {
                const D = 24 * (.7 + .3 * g.stars),
                    t = T.head.y + 40,
                    i = [];
                for (let r = 0; r < 5; r++) {
                    const c = (r / 5 + m) * ze;
                    i.push(ue(T.head.x + q(c) * D, t + 1.5 * S(c * 2), T.head.z + S(c) * D))
                }
                i.sort((r, c) => r.z - c.z);
                for (const r of i) {
                    if (r.z < T.head.z ? !R : !d) continue;
                    const b = et(r),
                        y = 4.1 * (.85 + .15 * (r.z - T.head.z) / D) * Ae(.4, 1, g.stars);
                    e.globalAlpha = w * Ge(g.stars * 1.5, 0, 1), Ot(e, () => {
                        e.beginPath();
                        for (let a = 0; a < 10; a++) {
                            const x = -ye / 2 + a * ye / 5,
                                u = a & 1 ? y * .52 : y;
                            a ? e.lineTo(b.x + q(x) * u, b.y + S(x) * u) : e.moveTo(b.x + q(x) * u, b.y + S(x) * u)
                        }
                        e.closePath()
                    }, rt.amber, null, 0)
                }
            }
            if (d && g.zzz > .01)
                for (let P = 0; P < 3; P++) {
                    const D = (m + P / 3) % 1,
                        t = nt(D, 0, .18) * (1 - nt(D, .72, 1)) * g.zzz;
                    if (t < .02) continue;
                    const i = Ae(2.4, 5.4, D),
                        r = M.x + 17 + D * 17 + S(D * 7) * 2.2,
                        c = M.y - 20 - D * 30,
                        b = -.14 + .1 * S(D * 6);
                    e.globalAlpha = w * t, e.save(), e.translate(r, c), e.rotate(b), Ot(e, () => {
                        e.beginPath(), e.moveTo(-i * .8, -i), e.lineTo(i * .8, -i), e.lineTo(-i * .8, i), e.lineTo(i * .8, i)
                    }, null, "#3a3a3a", Ae(1.5, 2.2, D)), e.restore()
                }
            if (d && g.hearts > .01)
                for (let P = 0; P < 3; P++) {
                    const D = (m + P / 3) % 1,
                        t = nt(D, 0, .15) * (1 - nt(D, .7, 1)) * g.hearts;
                    if (t < .02) continue;
                    const i = P === 1 ? -1 : 1,
                        r = Ae(2.6, 4.8, nt(D, 0, .5)),
                        c = M.x + i * (22 + 9 * D + 2.5 * S(D * 9 + P)),
                        b = M.y - 14 - D * 32;
                    e.globalAlpha = w * t, e.save(), e.translate(c, b), e.rotate(.16 * S(D * 8 + P)), e.scale(r, r);
                    const y = () => {
                        e.beginPath(), e.moveTo(0, 1), e.bezierCurveTo(-1.5, -.05, -1.15, -1.15, -.5, -1.05), e.bezierCurveTo(-.2, -1, 0, -.75, 0, -.5), e.bezierCurveTo(0, -.75, .2, -1, .5, -1.05), e.bezierCurveTo(1.15, -1.15, 1.5, -.05, 0, 1), e.closePath()
                    };
                    e.lineJoin = "round", e.strokeStyle = rt.sticker, e.lineWidth = 2.6 / r, y(), e.stroke(), e.fillStyle = rt.amber, e.fill(), e.restore()
                }
            if (d && g.meow > .01 && qn(e, T, g, p, w), R && g.purr > .01) {
                const P = et(ht(T.chest, T.head, .15)),
                    D = T.pelvis.x,
                    t = T.chest.x,
                    i = ee(D - 17, t - 18, M.x - 24),
                    r = H(D + 17, t + 18, M.x + 24);
                e.lineCap = "round";
                for (const c of [-1, 1])
                    for (let b = 0; b < 3; b++) {
                        const y = (m * 2 + b / 3) % 1,
                            a = 29 + y * 11,
                            x = nt(y, 0, .25) * (1 - nt(y, .55, 1)) * g.purr;
                        if (x < .02) continue;
                        e.globalAlpha = w * x, e.strokeStyle = rt.grey, e.lineWidth = 1.5;
                        const u = .3;
                        e.beginPath(), e.arc(c > 0 ? r - 24 : i + 24, P.y, a, c > 0 ? -u : ye - u, c > 0 ? u : ye + u), e.stroke()
                    }
            }
            const O = T._.F.dir(ue(0, 0, 1)),
                B = g.impactL || 0,
                re = g.impactR || 0,
                j = B > .01 && re > .01;
            if (O.z > .1 ? d : R)
                for (const [P, D] of j ? [
                        [H(B, re), ht(T.legFL.foot, T.legFR.foot, .5)]
                    ] : [
                        [B, T.legFL.foot],
                        [re, T.legFR.foot]
                    ]) {
                    if (P < .01) continue;
                    const t = D,
                        i = o.root.y,
                        r = (j ? 17 : 11) + (1 - P) * 7,
                        c = (3 + 5 * P) * (j ? 1.15 : 1),
                        b = we(O.x, O.z);
                    e.globalAlpha = w * Ge(P * 1.8, 0, 1), e.lineCap = "round";
                    for (const y of [0, 1]) {
                        e.beginPath();
                        for (let a = -2; a <= 2; a++) {
                            const x = b + a * .62,
                                u = a & 1 ? .6 : 1,
                                k = S(x),
                                E = q(x);
                            e.moveTo(t.x + k * r, (t.z + E * r) * l - i * ve), e.lineTo(t.x + k * (r + c * u), (t.z + E * (r + c * u)) * l - i * ve)
                        }
                        e.strokeStyle = y ? "#2b2b2b" : rt.sticker, e.lineWidth = y ? 2 : 4.4, e.stroke()
                    }
                }
            e.restore()
        }

        function Nn(e, o, f) {
            const z = 1 / f,
                p = (g, F) => {
                    e.strokeStyle = F, e.lineWidth = H(1.1, 1.4 * z), e.beginPath(), g.forEach((T, m) => {
                        const d = et(T);
                        m ? e.lineTo(d.x, d.y) : e.moveTo(d.x, d.y)
                    }), e.stroke(), e.fillStyle = "#fff", g.forEach(T => {
                        const m = et(T);
                        e.beginPath(), e.arc(m.x, m.y, H(1.15, 1.5 * z), 0, ze), e.fill(), e.lineWidth = H(.5, .7 * z), e.stroke()
                    })
                };
            e.lineCap = e.lineJoin = "round", p([o.chest, o.legFL.hip, o.legFL.knee, o.legFL.paw, o.legFL.toe], "#33b5e5"), p([o.pelvis, o.legBL.hip, o.legBL.knee, o.legBL.paw, o.legBL.toe], "#33b5e5"), p([o.chest, o.legFR.hip, o.legFR.knee, o.legFR.paw, o.legFR.toe], "#ff5d73"), p([o.pelvis, o.legBR.hip, o.legBR.knee, o.legBR.paw, o.legBR.toe], "#ff5d73"), p([o.pelvis].concat(o.tail), "#b07cff"), p([o.head, o.earL.base, o.earL.tip], "#5fd38d"), p([o.head, o.earR.base, o.earR.tip], "#5fd38d"), p([o.pelvis, o.spine, o.chest, o.neck, o.head], "#EAB73C")
        }

        function Pn(e, o, f) {
            const z = f || {},
                p = z.scale || 1;
            $t(z.coat), ke.pose && (o = ke.pose(o, rn));
            let g = p;
            if (e.getTransform) {
                const d = e.getTransform();
                g *= Ne(d.a, d.b) || 1
            }
            const F = g > 3,
                T = F ? 1 : 2,
                m = yn(o);
            return Ln(m, o, !1), e.save(), e.translate(z.x || 0, z.y || 0), e.scale(p, p), z.shadow !== !1 && In(e, o, F), z.fx !== !1 && gt(e, o, {
                layer: "back"
            }, m), F && Ln(m, o, !0), Fn(T), Vn(g, T, m, o), z.outline !== !1 && (e.fillStyle = rt.sticker, gn(e, xn(bt, Ee.outline, 6)), e.fill()), e.fillStyle = Oe.fur, gn(e, xn(bt, 0, 1)), e.fill(), ke.paint && (e.save(), e.clip(), ke.paint(e, m, o, rn, {
                hi: F,
                coat: Oe
            }), e.restore(), gn(e, xn(bt, 0, 1))), Oe.stripe && (e.save(), e.clip(), Yn(e, m, o, F), e.restore()), Mn(e, m, o, g / 1, F), z.rim !== !1 && Ut(e, g, m), z.fx !== !1 && gt(e, o, {
                layer: "front",
                view: z.view && [(z.view[0] - (z.x || 0)) / p, (z.view[1] - (z.y || 0)) / p, (z.view[2] - (z.x || 0)) / p, (z.view[3] - (z.y || 0)) / p]
            }, m), z.debug && Nn(e, m, p), e.restore(), m
        }
        const rn = {
                V: ue,
                add: Ie,
                sub: he,
                dot: Dt,
                len: ln,
                nrm: ot,
                lerpV: ht,
                cross: At,
                bez: Yt,
                rot: cn,
                mix: Ae,
                clamp: Ge,
                smooth: nt,
                project: et,
                decal: En,
                strokeDecal: Xn,
                band: Rn,
                inkLine: kn,
                sticker: Ot,
                LETTERS: Ht,
                COL: rt,
                SE: l,
                CE: ve,
                TAU: ze,
                depthAt: un,
                BODY: $e,
                TAIL: st,
                SKULL: $,
                EARL: Tt,
                EARR: mt,
                get DIM() {
                    return Ee
                },
                hp: (e, o, f, z) => e._.hp(o, f, z),
                dir: (e, o) => e._.F.dir(o),
                up: e => e._.up,
                back: e => e._.back,
                spine: (e, o) => Yt(e.pelvis, e._.mid, e.chest, o),
                lump: (e, o, f, z, p, g, F, T) => {
                    const m = o.headAxes,
                        d = et(o._.hp(f, z, p)),
                        R = [et(m.x), et(m.y), et(m.z)],
                        M = [g, F, T];
                    for (let w = 0; w < 40; w++) {
                        const O = w / 40 * ze,
                            B = q(O),
                            re = S(O);
                        let j = 0,
                            P = 0,
                            D = 0;
                        const t = R.map((i, r) => {
                            const c = (i.x * B + i.y * re) * M[r];
                            return D += c * c, c
                        });
                        D = Ze(D) || 1, R.forEach((i, r) => {
                            j += i.x * M[r] * t[r] / D, P += i.y * M[r] * t[r] / D
                        }), w ? e.lineTo(d.x + j, d.y + P) : e.moveTo(d.x + j, d.y + P)
                    }
                    e.closePath()
                }
            },
            On = {
                solve: (e => (o, ...f) => ($t(), e(ke.pose ? ke.pose(o, rn) : o, ...f)))(yn),
                draw: Pn,
                drawFx: gt,
                project: et,
                addAnimal: wt,
                ANIMALS: on,
                get animal() {
                    return _t[Qe].animal || "cat"
                },
                get DIM() {
                    return Ee
                },
                COLORS: rt,
                COATS: _t,
                ELEVATION: lt,
                get coat() {
                    return Qe
                },
                set coat(e) {
                    _t[e] && (Qe = e)
                }
            };
        Ye.CatRig = On, typeof module < "u" && (module.exports = On)
    }(typeof globalThis < "u" ? globalThis : window),
    function(Ye) {
        const _e = Ye.CatPose || (typeof require < "u" ? require("./pose.js") : null),
            {
                make: lt,
                DEG: l
            } = _e,
            ve = Math.PI * 2,
            S = n => Math.sin(n * ve),
            q = n => Math.cos(n * ve),
            Ze = (n, s = 0, v = 1) => n < s ? s : n > v ? v : n,
            ge = (n, s, v) => n + (s - n) * v,
            ee = (n, s, v) => (v = Ze((v - n) / (s - n)), v * v * (3 - 2 * v)),
            H = n => n - Math.floor(n),
            ye = (n, s, v) => {
                const L = Math.abs(n - s) / v;
                return L >= 1 ? 0 : (1 + Math.cos(L * Math.PI)) / 2
            },
            Ne = (n, s, v, L) => ee(s, s + L, n) * (1 - ee(v - L, v, n)),
            we = n => {
                const s = {};
                for (const v in n) s[v] = Object.assign({}, n[v]);
                return s
            },
            ze = (n, s) => _e.merge(we(n), s),
            rt = (n, s) => {
                for (const v in s)
                    for (const L in s[v]) n[v][L] += s[v][L];
                return n
            };

        function Wt(n, s = {}) {
            const v = n.length,
                L = n.map(pe => pe[0]),
                N = Object.keys(n[0][1]),
                I = {};
            for (const pe of N) {
                I[pe] = {};
                for (const Xe in n[0][1][pe]) {
                    const ne = n.map($ => $[1][pe][Xe]),
                        Me = [],
                        $e = new Array(v).fill(0),
                        st = new Array(v).fill(0);
                    for (let $ = 0; $ < v - 1; $++) Me.push((ne[$ + 1] - ne[$]) / (L[$ + 1] - L[$]));
                    for (let $ = 1; $ < v - 1; $++) {
                        if (n[$][2] === "hit") {
                            $e[$] = 2 * Me[$ - 1], st[$] = 0;
                            continue
                        }
                        if (Me[$ - 1] * Me[$] > 0) {
                            const Tt = L[$] - L[$ - 1],
                                mt = L[$ + 1] - L[$],
                                sn = 2 * mt + Tt,
                                Ln = mt + 2 * Tt;
                            $e[$] = st[$] = (sn + Ln) / (sn / Me[$ - 1] + Ln / Me[$])
                        }
                    }
                    I[pe][Xe] = {
                        v: ne,
                        mi: $e,
                        mo: st
                    }
                }
            }
            const Be = (pe, Xe) => {
                let ne = 0;
                for (; ne < v - 2 && Xe >= L[ne + 1];) ne++;
                const Me = L[ne + 1] - L[ne],
                    $e = Ze((Xe - L[ne]) / Me),
                    st = $e * $e,
                    $ = st * $e;
                return (2 * $ - 3 * st + 1) * pe.v[ne] + ($ - 2 * st + $e) * Me * pe.mo[ne] + (3 * st - 2 * $) * pe.v[ne + 1] + ($ - st) * Me * pe.mi[ne + 1]
            };
            return pe => {
                const Xe = {};
                for (const ne of N) {
                    const Me = s[ne] || 0,
                        $e = Me ? Ze(pe - Me * ee(0, 3 * Me, pe) * (1 - ee(1 - 3 * Me, 1, pe))) : pe;
                    Xe[ne] = {};
                    for (const st in I[ne]) Xe[ne][st] = Be(I[ne][st], $e)
                }
                return Xe
            }
        }
        const _t = n => _e.merge(lt({
                pelvis: {
                    y: 28,
                    z: -16.5
                },
                chest: {
                    y: 29.5,
                    z: 14
                },
                head: {
                    y: 53,
                    z: 23
                }
            }), n || {}),
            Zt = _t({
                tail: {
                    lift: 50 * l,
                    curlUp: 55 * l,
                    side: 0,
                    curlSide: 0
                }
            });

        function on(n) {
            const s = we(Zt),
                v = .5 - .5 * q(2 * n);
            s.chest.y += .9 * v, s.pelvis.y += .5 * v, s.head.y += 1.4 * (.5 - .5 * q(2 * n - .08)), s.head.x += .9 * S(n), s.head.yaw += 6 * l * ye(n, .62, .2), s.head.roll += 4 * l * ye(n, .62, .22), s.pelvis.x += .7 * S(n), s.chest.x += .7 * S(n), s.tail.side += 14 * l * S(n), s.tail.curlSide += 30 * l * S(n - .14), s.tail.curlUp += 8 * l * S(2 * n - .2), s.eyes.open = 1 - ye(n, .3, .035) - 0;
            const L = ye(n, .545, .022) + .7 * ye(n, .6, .022);
            return s.earL.splay += 24 * l * L, s.earL.pitch += 14 * l * L, s
        }
        const Qe = on(0),
            Oe = {
                stride: 40,
                duty: .62
            },
            ke = {
                legBL: 0,
                legFL: .25,
                legBR: .5,
                legFR: .75
            };

        function Ee(n, s, v, L) {
            n = H(n);
            const N = s * v / 2;
            if (n < v) return {
                z: N - s * n,
                y: 0,
                curl: 0,
                swing: 0
            };
            const I = (n - v) / (1 - v),
                Be = 1 - v,
                pe = -s * Be,
                Xe = I * I,
                ne = Xe * I,
                Me = (2 * ne - 3 * Xe + 1) * -N + (ne - 2 * Xe + I) * pe + (3 * Xe - 2 * ne) * N + (ne - Xe) * pe,
                $e = L * Math.pow(Math.sin(Math.PI * Math.pow(I, .85)), 1.25);
            return {
                z: Me,
                y: $e,
                curl: Math.pow(Math.sin(Math.PI * Math.pow(I, .7)), 2),
                swing: Math.sin(Math.PI * I)
            }
        }

        function $t(n) {
            const s = _t();
            for (const v in ke) {
                const L = Ee(n - ke[v], Oe.stride, Oe.duty, v[3] === "F" ? 10.5 : 9),
                    N = v[4] === "L" ? 1 : -1,
                    I = s[v];
                I.z += L.z, I.y = L.y, I.curl = .8 * L.curl, I.x = N * (8.6 - 1.4 * L.swing)
            }
            return s.pelvis.y = 27.4 + 1.3 * q(2 * n - .62), s.chest.y = 29 + 1.3 * q(2 * n - .62 - .5), s.pelvis.x = 1.6 * q(n - .31), s.chest.x = 1.4 * q(n - .56), s.pelvis.roll = 6 * l * q(n - .31), s.chest.roll = 5 * l * q(n - .56), s.head.y = 52 + 1.2 * q(2 * n - 1.28), s.head.z = 24.5 + .8 * q(2 * n - .3), s.head.x = 1 * q(n - .62), s.head.pitch = 3 * l + 2.2 * l * q(2 * n - .2), s.head.roll = -2 * l * q(n - .6), s.earL.pitch = s.earR.pitch = 5 * l + 3 * l * q(2 * n - .45), Object.assign(s.tail, {
                lift: 48 * l + 4 * l * q(2 * n - .8),
                curlUp: 62 * l + 9 * l * q(2 * n - 1.05),
                side: 12 * l * q(n - .45),
                curlSide: 30 * l * q(n - .68)
            }), s
        }
        const wt = {
                stride: 100,
                duty: .27
            },
            Ge = {
                legBL: 0,
                legBR: .07,
                legFR: .43,
                legFL: .51
            };

        function nt(n) {
            const s = _t(),
                v = q(n - .36),
                L = .5 + .5 * q(2 * n - .74);
            for (const N in Ge) {
                const I = N[3] === "F",
                    Be = N[4] === "L" ? 1 : -1,
                    pe = Ee(n - Ge[N], wt.stride, wt.duty, I ? 13 : 12),
                    Xe = s[N];
                Xe.z = (I ? 22 : -16) + pe.z, Xe.y = pe.y, Xe.curl = .9 * pe.curl, Xe.x = Be * (I ? 7.5 : 9)
            }
            return s.pelvis.y = 26 + 4 * L + 4.5 * q(n - .86), s.chest.y = 27 + 4 * L + 4 * q(n - .3), s.pelvis.z = -16 - 4.5 * v, s.chest.z = 14 + 5 * v, s.head.y = 47 + 4 * L + 2.6 * q(n - .36), s.head.z = 27 + 5 * v, s.head.pitch = 7 * l - 6 * l * q(n - .42), s.earL.pitch = s.earR.pitch = 18 * l + 7 * l * q(n - .62), s.earL.splay = s.earR.splay = 6 * l, Object.assign(s.tail, {
                lift: 20 * l + 13 * l * q(n - .16),
                curlUp: 12 * l + 28 * l * q(n - .42),
                side: 5 * l * S(n),
                curlSide: 10 * l * S(n - .15),
                wave: .1,
                phase: -ve * n
            }), s.shadow.scale = 1 - .1 * L, s.shadow.alpha = 1 - .15 * L, s
        }
        const Ae = lt({
            pelvis: {
                y: 14,
                z: -6
            },
            chest: {
                y: 33,
                z: 3.5
            },
            head: {
                y: 62.5,
                z: 12,
                yaw: .47,
                roll: .15,
                pitch: -.04
            },
            legFL: {
                x: 7.5,
                z: 18
            },
            legFR: {
                x: -7.5,
                z: 18
            },
            legBL: {
                x: 16,
                z: 8
            },
            legBR: {
                x: -16,
                z: 8
            },
            tail: {
                lift: 0,
                side: 2.35,
                curlUp: 0,
                curlSide: -2.1
            }
        });

        function ue(n) {
            const s = we(Ae),
                v = .5 - .5 * q(2 * n);
            s.chest.y += .9 * v, s.head.y += 1.3 * (.5 - .5 * q(2 * n - .08)), s.head.x += .5 * S(n), s.head.roll += 3 * l * S(n), s.tail.curlSide += 16 * l * S(n - .1), s.tail.side += 4 * l * S(n), s.tail.curlUp += 14 * l * ye(n, .55, .13), s.eyes.open = 1 - ye(n, .4, .035);
            const L = ye(n, .7, .025);
            return s.earR.splay += 22 * l * L, s.earR.pitch += 12 * l * L, s
        }

        function Ie(n) {
            const s = we(Ae),
                v = .5 - .5 * q(2 * n);
            s.chest.y += .8 * v, s.head.y += 1.3 * (.5 - .5 * q(2 * n - .08));
            const L = Ne(n, .12, .46, .09),
                N = Ne(n, .58, .92, .09);
            return s.head.roll += 9 * l * L - 8 * l * N, s.head.x += 1.6 * L - 1.4 * N, s.earL.splay += 5 * l * L, s.earR.splay += 5 * l * N, s.eyes.lookX = 0, s.eyes.open = 1 - ye(n, .53, .03), s.tail.curlSide += 16 * l * S(n - .1), s.tail.side += 4 * l * S(n), s.spinner.alpha = 1, s.spinner.phase = H(.75 + 4 * n), s
        }
        const he = lt({
            pelvis: {
                x: 6,
                y: 12,
                z: -15
            },
            chest: {
                x: -2,
                y: 12,
                z: 5
            },
            head: {
                x: 4,
                y: 14,
                z: 22,
                yaw: 52 * l,
                pitch: 10 * l,
                roll: 14 * l
            },
            earL: {
                pitch: 8 * l,
                splay: 6 * l
            },
            earR: {
                pitch: 8 * l,
                splay: 4 * l
            },
            legFL: {
                x: 13,
                z: 9,
                curl: 1
            },
            legFR: {
                x: -4,
                z: 16,
                curl: 1
            },
            legBL: {
                x: 17,
                z: 1,
                curl: .6
            },
            legBR: {
                x: -9,
                z: -10,
                curl: .6
            },
            tail: {
                lift: -10 * l,
                side: 84 * l,
                curlUp: 0,
                curlSide: 140 * l
            },
            eyes: {
                open: 0
            },
            shadow: {
                scale: 1.05
            }
        });

        function Dt(n) {
            const s = we(he),
                v = .5 - .5 * q(n);
            s.root.squash = 1 + .035 * v, s.chest.y += 1.3 * v, s.pelvis.y += 1 * v, s.head.y += .7 * (.5 - .5 * q(n - .08)), s.tail.curlSide += 5 * l * v;
            const L = ye(n, .72, .03) + .6 * ye(n, .79, .03);
            return s.earL.splay += 14 * l * L, s.fx.zzz = 1, s.fx.phase = n, s
        }
        const ln = Dt(0),
            ot = (() => {
                const n = ze(Ae, {
                        eyes: {
                            open: 1
                        },
                        head: {
                            pitch: 3 * l
                        }
                    }),
                    s = ze(Ae, {
                        pelvis: {
                            y: 11,
                            z: -12
                        },
                        chest: {
                            y: 12,
                            z: 6
                        },
                        head: {
                            y: 32,
                            z: 16,
                            pitch: 6 * l,
                            yaw: 8 * l
                        },
                        legFL: {
                            x: 8,
                            z: 24
                        },
                        legFR: {
                            x: -8,
                            z: 24
                        },
                        legBL: {
                            x: 13,
                            z: -5
                        },
                        legBR: {
                            x: -12,
                            z: -6
                        },
                        tail: {
                            side: 112 * l,
                            curlSide: 0
                        },
                        eyes: {
                            open: .78
                        }
                    }),
                    v = ze(he, {
                        pelvis: {
                            y: 13
                        },
                        head: {
                            y: 22,
                            x: 5,
                            z: 21,
                            yaw: 36 * l,
                            roll: 5 * l,
                            pitch: 2 * l
                        },
                        chest: {
                            y: 13
                        },
                        legFL: {
                            z: 19,
                            curl: .6
                        },
                        legFR: {
                            z: 19,
                            curl: .6
                        },
                        tail: {
                            curlSide: 100 * l
                        },
                        eyes: {
                            open: .08
                        }
                    }),
                    L = ze(ln, {
                        root: {
                            squash: .95
                        },
                        head: {
                            y: 13.2
                        },
                        fx: {
                            zzz: 0
                        }
                    });
                return Wt([
                    [0, Qe],
                    [.26, n],
                    [.36, ze(n, {
                        head: {
                            y: 61
                        }
                    })],
                    [.58, s],
                    [.78, v],
                    [.9, L],
                    [1, ln]
                ], {
                    tail: .05,
                    earL: .03,
                    earR: .03,
                    head: .02
                })
            })();

        function ht(n) {
            const s = ot(n);
            return s.eyes.open *= 1 - ye(n, .33, .045), s.legBL.y += 3.5 * ye(n, .12, .07), s.legBR.y += 3.5 * ye(n, .19, .07), s.legFL.y += 3 * ye(n, .43, .05), s.legFR.y += 3 * ye(n, .5, .05), s.fx.zzz = ee(.92, 1, n), s.fx.phase = 0, s
        }
        const At = (() => {
            const n = ze(he, {
                    head: {
                        y: 24,
                        x: 8,
                        yaw: 26 * l,
                        roll: 4 * l,
                        pitch: 0
                    },
                    eyes: {
                        open: .55
                    },
                    fx: {
                        zzz: 0
                    }
                }),
                s = ze(Qe, {
                    pelvis: {
                        y: 21,
                        z: -14
                    },
                    chest: {
                        y: 19,
                        z: 7
                    },
                    head: {
                        y: 40,
                        z: 18,
                        pitch: 4 * l
                    },
                    legFL: {
                        z: 20
                    },
                    legFR: {
                        z: 20
                    },
                    tail: {
                        lift: 30 * l,
                        side: 20 * l,
                        curlSide: 30 * l
                    },
                    eyes: {
                        open: .6
                    }
                }),
                v = ze(Qe, {
                    pelvis: {
                        y: 32,
                        z: -18
                    },
                    chest: {
                        y: 13,
                        z: 7
                    },
                    head: {
                        y: 27,
                        z: 21,
                        pitch: -8 * l
                    },
                    legFL: {
                        x: 11,
                        z: 38
                    },
                    legFR: {
                        x: -11,
                        z: 38
                    },
                    legBL: {
                        x: 11,
                        z: -18
                    },
                    legBR: {
                        x: -11,
                        z: -18
                    },
                    earL: {
                        pitch: 13 * l,
                        splay: 10 * l
                    },
                    earR: {
                        pitch: 13 * l,
                        splay: 10 * l
                    },
                    tail: {
                        lift: 88 * l,
                        curlUp: 55 * l
                    },
                    eyes: {
                        open: 0
                    }
                }),
                L = ze(v, {
                    pelvis: {
                        y: 33.5,
                        z: -19
                    },
                    chest: {
                        y: 11.5
                    },
                    head: {
                        y: 25,
                        pitch: -14 * l
                    },
                    legFL: {
                        z: 40
                    },
                    legFR: {
                        z: 40
                    },
                    tail: {
                        lift: 96 * l,
                        curlUp: 40 * l
                    }
                }),
                N = ze(Qe, {
                    pelvis: {
                        y: 27
                    },
                    chest: {
                        y: 31,
                        z: 15
                    },
                    head: {
                        y: 55,
                        z: 24,
                        pitch: -3 * l
                    },
                    eyes: {
                        open: .35
                    }
                });
            return Wt([
                [0, ln],
                [.13, n],
                [.2, ze(n, {
                    head: {
                        y: 24.6
                    }
                })],
                [.34, s],
                [.46, v],
                [.6, L],
                [.74, N],
                [.9, ze(Qe, {})],
                [1, Qe]
            ], {
                tail: .035,
                earL: .025,
                earR: .025
            })
        })();

        function Yt(n) {
            const s = At(n);
            s.fx.zzz = 1 - ee(0, .09, n), s.fx.phase = 0, s.legFL.y += 4 * ye(n, .27, .05) + 3 * ye(n, .4, .05) + 5 * ye(n, .66, .05), s.legFR.y += 4 * ye(n, .31, .05) + 3 * ye(n, .43, .05) + 5 * ye(n, .7, .05);
            const v = Ne(n, .44, .62, .05) * Math.sin(n * 230);
            return s.tail.curlSide += 8 * l * v, cn(s, n, .76, .93, 3.5), s.eyes.open *= 1 - ye(n, .17, .03), s
        }

        function cn(n, s, v, L, N) {
            if (s <= v || s >= L) return;
            const I = (s - v) / (L - v),
                Be = Math.pow(Math.sin(Math.PI * I), 1.2),
                pe = S(N * I),
                Xe = S(N * I - .16);
            n.head.roll += 15 * l * Be * pe, n.head.yaw += 13 * l * Be * pe, n.earL.splay += 20 * l * Be * (.6 - Xe), n.earR.splay += 20 * l * Be * (.6 + Xe), n.chest.roll += 4 * l * Be * S(N * I - .1), n.tail.curlSide -= 14 * l * Be * S(N * I - .3), n.eyes.open *= 1 - .95 * ee(0, .2, I) * (1 - ee(.8, 1, I))
        }
        const et = .4,
            Xt = {
                x: 5,
                z: 40
            };

        function Bn(n) {
            const s = we(n);
            for (const L of ["ear", "leg"])
                for (const N in n)
                    if (N.startsWith(L) && N.endsWith("L")) {
                        const I = N.slice(0, -1) + "R";
                        s[N] = Object.assign({}, n[I]), s[I] = Object.assign({}, n[N])
                    } for (const L in s)
                for (const N of ["x", "yaw", "roll", "side", "curlSide", "lookX"]) N in s[L] && (s[L][N] = -s[L][N] || 0);
            const v = s.fx.impactL;
            return s.fx.impactL = s.fx.impactR, s.fx.impactR = v, s
        }
        const yn = (n, s) => {
                const v = s ? ze(n, {
                    root: {
                        yaw: 24 * l
                    },
                    pelvis: {
                        x: 0,
                        y: 21,
                        z: -13
                    },
                    chest: {
                        x: -4,
                        y: 36,
                        z: 7,
                        roll: 10 * l
                    },
                    head: {
                        x: -9,
                        y: 57,
                        z: 14,
                        yaw: 2 * l,
                        pitch: 2 * l,
                        roll: -16 * l
                    },
                    legFL: {
                        x: 38,
                        y: 55,
                        z: 10,
                        curl: .1
                    }
                }) : ze(n, {
                    root: {
                        yaw: 0
                    },
                    pelvis: {
                        x: 0,
                        y: 21,
                        z: -15
                    },
                    chest: {
                        x: -4,
                        y: 36,
                        z: 2,
                        roll: 10 * l
                    },
                    head: {
                        x: -9,
                        y: 57,
                        z: 6,
                        yaw: 4 * l,
                        pitch: 2 * l,
                        roll: -14 * l
                    },
                    legFL: {
                        x: 27,
                        y: 47,
                        z: 26,
                        curl: .15
                    }
                });
                _e.merge(v, {
                    legFR: {
                        z: 16
                    },
                    earL: {
                        pitch: 10 * l
                    },
                    earR: {
                        pitch: 10 * l
                    },
                    tail: {
                        side: -10 * l,
                        curlSide: -24 * l
                    }
                });
                const L = ze(n, {
                        pelvis: {
                            x: 0,
                            y: 26.5,
                            z: -12
                        },
                        chest: {
                            x: 2,
                            y: 20.5,
                            z: 18,
                            roll: 7 * l
                        },
                        head: {
                            x: 0,
                            y: 39,
                            z: 25,
                            yaw: 6 * l,
                            pitch: 14 * l,
                            roll: 5 * l
                        },
                        legFL: {
                            x: Xt.x,
                            y: 0,
                            z: Xt.z,
                            curl: 0
                        },
                        legFR: {
                            z: 16
                        },
                        earL: {
                            pitch: 24 * l,
                            splay: 6 * l
                        },
                        earR: {
                            pitch: 24 * l,
                            splay: 6 * l
                        },
                        tail: {
                            lift: 60 * l,
                            side: 4 * l,
                            curlSide: 4 * l
                        }
                    }),
                    N = ze(L, {
                        chest: {
                            y: 19.8
                        },
                        head: {
                            y: 38
                        },
                        legFL: {
                            z: Xt.z + .6
                        }
                    }),
                    I = ze(n, {
                        chest: {
                            y: 28,
                            z: 14.5
                        },
                        head: {
                            y: 50,
                            z: 23.5,
                            pitch: 4 * l
                        },
                        legFL: {
                            x: 9,
                            y: 7,
                            z: 25,
                            curl: .5
                        }
                    });
                return Wt([
                    [0, n],
                    [.24, v],
                    [et, L, "hit"],
                    [.55, N],
                    [.76, I],
                    [1, n]
                ], {
                    tail: .07,
                    earL: .03,
                    earR: .03
                })
            },
            Re = n => {
                const s = yn(n, !0),
                    v = yn(n, !1);
                return (L, N) => _e.lerp(v(L), s(L), N)
            },
            de = Re(Qe),
            ce = Re(Bn(Qe)),
            me = -45 * l;

        function Q(n, s, v) {
            let L = (v > 0 ? de : ce)(n, s);
            const N = Math.cos(L.root.yaw),
                I = Math.sin(L.root.yaw);
            for (const Be of ["legFR", "legBL", "legBR"]) {
                const pe = L[Be],
                    Xe = pe.x,
                    ne = pe.z;
                pe.x = Xe * N - ne * I, pe.z = ne * N + Xe * I
            }
            return L.fx.impactL = n < et ? 0 : Math.pow(Ze(1 - (n - et) / .36), 1.4), n >= et && (L.fx.phase = n < 1 ? Ze((n - et) / .36) : 0), v > 0 ? L : Bn(L)
        }
        const te = (n, s) => Math.max(ee(-.6, .6, -s * Math.sin(n)), ee(-.1, .6, -Math.cos(n))),
            K = (n, s = me) => Q(n, te(s, 1), 1),
            Pe = (n, s = me) => Q(n, te(s, -1), -1),
            pt = (() => {
                const n = (Be, pe) => ze(Qe, Object.assign(Be, {
                        legFL: pe,
                        legFR: Object.assign({}, pe, {
                            x: -pe.x
                        })
                    })),
                    s = n({
                        pelvis: {
                            y: 22,
                            z: -15
                        },
                        chest: {
                            y: 25,
                            z: 9
                        },
                        head: {
                            x: 0,
                            y: 46,
                            z: 19,
                            pitch: 6 * l
                        },
                        earL: {
                            pitch: 8 * l
                        },
                        earR: {
                            pitch: 8 * l
                        }
                    }, {
                        x: 11,
                        y: 4,
                        z: 19,
                        curl: .5
                    }),
                    v = n({
                        pelvis: {
                            x: 0,
                            y: 21,
                            z: -13
                        },
                        chest: {
                            x: 0,
                            y: 43,
                            z: 0
                        },
                        head: {
                            x: 0,
                            y: 65,
                            z: 6,
                            yaw: 0,
                            pitch: -4 * l,
                            roll: 0
                        },
                        earL: {
                            pitch: 10 * l,
                            splay: 8 * l
                        },
                        earR: {
                            pitch: 10 * l,
                            splay: 8 * l
                        },
                        tail: {
                            lift: 25 * l,
                            curlUp: 50 * l,
                            side: 0,
                            curlSide: 0
                        },
                        eyes: {
                            open: 1.12
                        }
                    }, {
                        x: 39,
                        y: 58,
                        z: 9,
                        curl: .1
                    }),
                    L = n({
                        pelvis: {
                            x: 0,
                            y: 28,
                            z: -11
                        },
                        chest: {
                            x: 0,
                            y: 19.5,
                            z: 18
                        },
                        head: {
                            x: 0,
                            y: 37,
                            z: 26,
                            yaw: 0,
                            pitch: 16 * l,
                            roll: 0
                        },
                        earL: {
                            pitch: 28 * l,
                            splay: 10 * l
                        },
                        earR: {
                            pitch: 28 * l,
                            splay: 10 * l
                        },
                        tail: {
                            lift: 72 * l,
                            side: 0,
                            curlSide: 0
                        }
                    }, {
                        x: 7.5,
                        y: 0,
                        z: Xt.z,
                        curl: 0
                    }),
                    N = ze(L, {
                        chest: {
                            y: 18.6
                        },
                        head: {
                            y: 35.5
                        }
                    }),
                    I = n({
                        chest: {
                            y: 28,
                            z: 14.5
                        },
                        head: {
                            x: 0,
                            y: 50,
                            z: 23.5,
                            pitch: 4 * l
                        }
                    }, {
                        x: 9.5,
                        y: 6,
                        z: 25,
                        curl: .5
                    });
                return Wt([
                    [0, Qe],
                    [.07, s],
                    [.27, v],
                    [et, L, "hit"],
                    [.56, N],
                    [.78, I],
                    [1, Qe]
                ], {
                    tail: .07,
                    earL: .03,
                    earR: .03
                })
            })();

        function He(n, s = me) {
            const v = pt(n),
                L = -38 * l * Math.sin(s) * ee(.04, .24, n) * (1 - ee(.28, et, n));
            v.root.yaw += L;
            for (const N of ["legBL", "legBR"]) {
                const I = v[N],
                    Be = I.x,
                    pe = I.z;
                I.x = Be * Math.cos(L) - pe * Math.sin(L), I.z = pe * Math.cos(L) + Be * Math.sin(L)
            }
            return v.fx.impactL = v.fx.impactR = n < et ? 0 : Math.pow(Ze(1 - (n - et) / .36), 1.4), n >= et && (v.fx.phase = n < 1 ? Ze((n - et) / .36) : 0), v
        }

        function ft(n, s, v, L, N, I, Be) {
            for (const pe in Be) {
                const Xe = H(s / v - Be[pe]),
                    ne = n[pe];
                let Me, $e = 0,
                    st = 0;
                if (Xe < L) Me = v * (L / 2 - Xe);
                else {
                    const mt = (Xe - L) / (1 - L);
                    Me = v * L * (ee(0, 1, mt) - .5), $e = Math.sin(Math.PI * mt), st = $e * $e
                }
                Me *= I;
                const $ = ne.x,
                    Tt = ne.z;
                ne.x = $ * Math.cos(Me) + Tt * Math.sin(Me), ne.z = Tt * Math.cos(Me) - $ * Math.sin(Me), ne.y += N * I * $e, ne.curl = Math.max(ne.curl, .9 * I * st)
            }
        }
        const We = {
                legFL: 0,
                legBR: .04,
                legFR: .5,
                legBL: .54
            },
            Se = (() => {
                const n = ze(Qe, {
                        chest: {
                            y: 27
                        },
                        head: {
                            y: 49,
                            pitch: 6 * l
                        },
                        pelvis: {
                            y: 26
                        },
                        tail: {
                            lift: 60 * l
                        }
                    }),
                    s = ze(Qe, {
                        chest: {
                            y: 32,
                            z: 14
                        },
                        pelvis: {
                            y: 29.5
                        },
                        head: {
                            y: 57,
                            z: 22,
                            pitch: -7 * l
                        },
                        tail: {
                            lift: 90 * l,
                            curlUp: 6 * l
                        }
                    });
                return Wt([
                    [0, Qe],
                    [.07, n],
                    [.17, s],
                    [.84, s],
                    [.93, ze(Qe, {
                        chest: {
                            y: 28.5
                        },
                        head: {
                            y: 51
                        }
                    })],
                    [1, Qe]
                ], {
                    tail: .03,
                    earL: .02,
                    earR: .02
                })
            })();

        function yt(n) {
            const s = Se(n),
                v = Ne(n, .07, .95, .1),
                L = Ze((n - .09) / .8),
                N = .16,
                I = ve * (L < N ? L * L / (2 * N) : L > 1 - N ? 1 - N - (1 - L) * (1 - L) / (2 * N) : L - N / 2) / (1 - N);
            s.root.yaw = n >= .89 ? ve : I;
            const Be = 6,
                pe = s.root.yaw / ve * Be;
            ft(s, s.root.yaw, ve / Be, .56, 12, Ne(n, .08, .92, .07), We);
            const Xe = .5 - .5 * q(2 * pe - .05);
            return s.chest.y += 1.9 * v * Xe, s.pelvis.y += 1.6 * v * (.5 - .5 * q(2 * pe - .12)), s.head.y += 2 * v * (.5 - .5 * q(2 * pe - .16)), s.head.roll += 7 * l * v * S(pe - .1), s.head.yaw += 14 * l * v, s.chest.roll += 4 * l * v * S(pe), s.pelvis.roll -= 4 * l * v * S(pe), s.tail.wave += .1 * v, s.tail.phase = -ve * 9 * n, s.tail.curlSide += 9 * l * v * Math.sin(ve * 17 * n) - 10 * l * v * Ne(n, .1, .9, .15), s.eyes.happy = ee(.09, .14, n) * (1 - ee(.9, .95, n)), s.fx.purr = v, s.fx.hearts = Ne(n, .16, .97, .1), s.fx.phase = n < 1 ? H(n * 2) : 0, s
        }
        const at = {
                a: .05,
                b: .4,
                turns: 3
            },
            G = (() => {
                const s = L => Math.min(1, L / .14) * Math.pow(1 - L, .75),
                    v = [0];
                for (let L = 0; L < 200; L++) v.push(v[L] + s((L + .5) / 200));
                return L => {
                    const N = Ze((L - at.a) / (at.b - at.a)) * 200,
                        I = Math.min(199, Math.floor(N));
                    return at.turns * ve * ge(v[I], v[I + 1], N - I) / v[200]
                }
            })(),
            St = (() => {
                const n = {
                        legFL: {
                            x: 14,
                            z: 19
                        },
                        legFR: {
                            x: -14,
                            z: 19
                        },
                        legBL: {
                            x: 14,
                            z: -19
                        },
                        legBR: {
                            x: -14,
                            z: -19
                        }
                    },
                    s = ze(Qe, {
                        root: {
                            yaw: -26 * l
                        },
                        chest: {
                            y: 22
                        },
                        pelvis: {
                            y: 21
                        },
                        head: {
                            y: 42,
                            yaw: -14 * l
                        },
                        tail: {
                            side: 20 * l,
                            curlSide: 40 * l
                        },
                        earL: {
                            pitch: 8 * l
                        },
                        earR: {
                            pitch: 8 * l
                        }
                    }),
                    v = ze(ze(Qe, n), {
                        chest: {
                            y: 26
                        },
                        pelvis: {
                            y: 24
                        },
                        head: {
                            y: 48,
                            pitch: -2 * l
                        },
                        earL: {
                            pitch: 8 * l,
                            splay: 14 * l
                        },
                        earR: {
                            pitch: 8 * l,
                            splay: 14 * l
                        },
                        tail: {
                            lift: 30 * l,
                            curlUp: 10 * l,
                            side: -25 * l,
                            curlSide: -95 * l
                        },
                        eyes: {
                            dizzy: .7
                        }
                    }),
                    L = ze(ze(Qe, n), {
                        root: {
                            roll: -10 * l
                        },
                        chest: {
                            x: 6,
                            y: 24
                        },
                        pelvis: {
                            x: 3,
                            y: 22
                        },
                        head: {
                            x: 12,
                            y: 44,
                            roll: -18 * l,
                            pitch: 4 * l
                        },
                        tail: {
                            lift: 45 * l,
                            side: 25 * l,
                            curlSide: 60 * l
                        },
                        eyes: {
                            dizzy: 1
                        },
                        legFR: {
                            y: 9,
                            x: -14,
                            z: 21,
                            curl: .3
                        },
                        legBR: {
                            y: 4
                        }
                    }),
                    N = ze(ze(Qe, n), {
                        root: {
                            roll: 13 * l,
                            yaw: -10 * l
                        },
                        chest: {
                            x: -6,
                            y: 25
                        },
                        pelvis: {
                            x: -4,
                            y: 22
                        },
                        head: {
                            x: -14,
                            y: 45,
                            roll: 20 * l,
                            pitch: -6 * l
                        },
                        tail: {
                            lift: 60 * l,
                            side: -20 * l,
                            curlSide: -50 * l
                        },
                        eyes: {
                            dizzy: 1
                        },
                        legFL: {
                            y: 17,
                            x: 18,
                            z: 22,
                            curl: .2
                        },
                        legBL: {
                            y: 9,
                            x: 17
                        }
                    }),
                    I = ze(Qe, {
                        root: {
                            roll: 90 * l,
                            yaw: -30 * l,
                            x: 24,
                            z: 6,
                            y: 7
                        },
                        chest: {
                            y: 25,
                            z: 11
                        },
                        pelvis: {
                            y: 25
                        },
                        head: {
                            x: -2,
                            y: 38,
                            z: 27,
                            yaw: 8 * l,
                            pitch: 40 * l
                        },
                        legFL: {
                            x: 12,
                            y: -6,
                            z: 18
                        },
                        legFR: {
                            x: -6,
                            y: -8,
                            z: 23
                        },
                        legBL: {
                            x: 12,
                            y: -6,
                            z: -18
                        },
                        legBR: {
                            x: -6,
                            y: -8,
                            z: -23
                        },
                        tail: {
                            lift: 25 * l,
                            side: -10 * l,
                            curlUp: 25 * l,
                            curlSide: 0
                        },
                        eyes: {
                            dizzy: 1
                        }
                    }),
                    Be = ze(I, {
                        root: {
                            roll: 150 * l,
                            yaw: -35 * l,
                            x: 12,
                            z: 9,
                            y: 9
                        },
                        head: {
                            y: 34,
                            yaw: -25 * l,
                            pitch: 62 * l
                        },
                        legFL: {
                            x: 24,
                            y: -13,
                            z: 13
                        },
                        legFR: {
                            x: -24,
                            y: -9,
                            z: 12
                        },
                        legBL: {
                            x: 26,
                            y: -8,
                            z: -22
                        },
                        legBR: {
                            x: -18,
                            y: -13,
                            z: -22
                        },
                        tail: {
                            side: 0,
                            curlUp: -20 * l,
                            curlSide: -55 * l
                        }
                    }),
                    pe = ze(Be, {
                        root: {
                            roll: 162 * l,
                            y: 13
                        },
                        head: {
                            pitch: 50 * l
                        },
                        legFL: {
                            x: 28,
                            y: -14,
                            z: 18
                        },
                        legBL: {
                            x: 30,
                            y: -8,
                            z: -28
                        },
                        legFR: {
                            x: -23,
                            y: -10
                        },
                        legBR: {
                            x: -21,
                            y: -14
                        },
                        tail: {
                            curlUp: 20 * l
                        }
                    }),
                    Xe = ze(Qe, {
                        root: {
                            roll: 34 * l,
                            yaw: -14 * l,
                            x: 8,
                            y: 3
                        },
                        chest: {
                            y: 18
                        },
                        pelvis: {
                            y: 17
                        },
                        head: {
                            x: 5,
                            y: 37,
                            z: 21,
                            pitch: 14 * l,
                            roll: -16 * l
                        },
                        eyes: {
                            dizzy: .5
                        },
                        legFL: {
                            x: 15,
                            z: 20
                        },
                        legFR: {
                            x: -6,
                            z: 17
                        },
                        legBL: {
                            x: 14
                        },
                        legBR: {
                            x: -7
                        }
                    }),
                    ne = ze(ze(Qe, n), {
                        chest: {
                            y: 25
                        },
                        pelvis: {
                            y: 23.5
                        },
                        head: {
                            y: 46,
                            pitch: 5 * l
                        }
                    });
                return Wt([
                    [0, Qe],
                    [.05, s],
                    [.13, v],
                    [.34, v],
                    [.43, L],
                    [.51, N],
                    [.57, I, "hit"],
                    [.61, pe],
                    [.65, Be],
                    [.82, Be],
                    [.885, Xe],
                    [.925, ne],
                    [1, Qe]
                ], {
                    tail: .02,
                    earL: .012,
                    earR: .012
                })
            })();

        function xt(n) {
            const s = n.root.x,
                v = n.root.z,
                L = Math.cos(n.root.roll),
                N = Math.sin(n.root.roll);
            n.root.x = n.root.z = 0;
            for (const I of ["pelvis", "chest", "head", "legFL", "legFR", "legBL", "legBR"]) n[I].x += s * L, n[I].y -= s * N, n[I].z += v;
            return n
        }

        function dn(n) {
            const s = xt(St(n)),
                v = Ze((n - at.a) / (at.b - at.a)),
                L = G(n),
                N = Ne(n, .07, .43, .05);
            s.root.yaw += L, ft(s, L, ve * .42, .5, 12, N, We), s.root.x += 3.5 * N * S(L / ve), s.root.z += 3.5 * N * q(L / ve), s.root.roll += 6 * l * N * S(v * 3), s.head.roll += 9 * l * N * S(v * 3 - .12);
            const I = Ne(n, .64, .85, .05),
                Be = (n - .64) / .115;
            return s.legFL.z += 3.5 * I * S(Be), s.legBL.z += 3 * I * S(Be - .3), s.legFR.z += 2 * I * S(Be - .5), s.legBR.y += 2 * I * S(Be - .2), s.head.roll += 7 * l * I * S(Be * .5), s.tail.curlUp += 40 * l * ye(n, .745, .05), s.eyes.dizzy = ee(.12, .2, n) * (1 - ee(.885, .9, n)), cn(s, n, .885, .985, 3), s.eyes.phase = n < .92 ? 3 * n * ve : 0, s.fx.stars = ee(.52, .6, n) * (1 - ee(.85, .9, n)), s.fx.phase = n < .95 ? H(n * 3) : 0, s
        }

        function ut(n, s) {
            const v = Ze(s / 34),
                L = .5 - .5 * q(2 * n),
                N = .5 - .5 * q(n),
                I = ze(Qe, {
                    pelvis: {
                        x: 0,
                        y: 32 - 2 * v,
                        z: -20 - 1.5 * N
                    },
                    chest: {
                        x: 0,
                        y: 15.5 + 8 * v + .6 * L,
                        z: 11 - N
                    },
                    head: {
                        x: 0,
                        y: 32 + 27 * v + .8 * L,
                        z: 21 - 9 * v - N,
                        yaw: 0,
                        roll: 3 * l * S(n),
                        pitch: (4 - 2 * v) * l
                    },
                    earL: {
                        pitch: 14 * l,
                        splay: 8 * l
                    },
                    earR: {
                        pitch: 14 * l,
                        splay: 8 * l
                    },
                    tail: {
                        lift: 74 * l,
                        curlUp: 34 * l,
                        side: 12 * l * S(n),
                        curlSide: 34 * l * S(n - .14)
                    }
                });
            for (const Be of [1, -1]) {
                const pe = I[Be > 0 ? "legFL" : "legFR"],
                    Xe = I[Be > 0 ? "legBL" : "legBR"];
                pe.x = Be * (6.5 - v), pe.y = s, pe.z = Xt.z, pe.curl = 0, Xe.z = -22
            }
            return I.eyes.open = 1 - ye(n, .5, .05), I
        }
        const jt = n => ut(n, 0),
            Lt = {
                pelvis: {
                    y: -1.5
                },
                chest: {
                    y: 3,
                    z: 1.5
                },
                head: {
                    y: 6,
                    z: 3,
                    pitch: -19 * l
                },
                earL: {
                    pitch: 20 * l,
                    splay: 16 * l
                },
                earR: {
                    pitch: 20 * l,
                    splay: 16 * l
                },
                tail: {
                    lift: 16 * l,
                    curlUp: -22 * l
                }
            },
            Rt = {
                up: .17,
                down: .72,
                end: .95
            },
            Jt = n => ee(.03, Rt.up, n) * (1 - ee(Rt.down, Rt.end, n)) - .16 * ye(n, .03, .05);

        function zn(n, s, v, L) {
            const N = s * (.6 + .4 * v),
                I = Ze(s),
                Be = Math.max(0, s) * v;
            for (const pe in Lt)
                for (const Xe in Lt[pe]) n[pe][Xe] += Lt[pe][Xe] * N;
            return n.mouth.open = Math.max(n.mouth.open, I * (.62 + .38 * v) * (1 + .07 * Math.sin(L * 41))), n.head.x += .5 * Be * Math.sin(L * 67), n.head.roll += 1.6 * l * Be * Math.sin(L * 53), n.eyes.happy = Math.max(n.eyes.happy, ee(.3, .7, s)), n.fx.meow = Math.max(n.fx.meow, I), n.fx.loud = v, n.fx.boil = Math.floor(L * 7) % 3, n
        }

        function fn(n) {
            return zn(we(Qe), Jt(n), 1, n * 1.1)
        }
        const vn = lt({
            root: {
                pivotY: 22
            },
            pelvis: {
                y: 18,
                z: -10
            },
            chest: {
                y: 26,
                z: 0
            },
            head: {
                y: 21,
                z: 14,
                pitch: 32 * l
            },
            legFL: {
                x: 7,
                y: 3,
                z: 6,
                curl: 1
            },
            legFR: {
                x: -7,
                y: 3,
                z: 6,
                curl: 1
            },
            legBL: {
                x: 9,
                y: 2,
                z: -2,
                curl: 1
            },
            legBR: {
                x: -9,
                y: 2,
                z: -2,
                curl: 1
            },
            tail: {
                lift: -115 * l,
                curlUp: -120 * l,
                ground: 0
            }
        });

        function Qt(n) {
            const s = we(vn),
                v = ve * n;
            s.root.pitch = v;
            const L = Math.pow(.5 + .5 * Math.cos(v - 130 * l), 1.5);
            return s.earL.pitch = s.earR.pitch = (10 + 85 * L) * l, s.root.y = 2 * L, s.shadow.scale = 1 - .06 * L, s
        }
        const Vt = {
                idle: {
                    label: "Idle",
                    duration: 4,
                    loop: !0,
                    frames: 32,
                    pose: on
                },
                walk: {
                    label: "Walk",
                    duration: .72,
                    loop: !0,
                    frames: 16,
                    pose: $t,
                    strideLength: Oe.stride
                },
                run: {
                    label: "Run",
                    duration: .44,
                    loop: !0,
                    frames: 12,
                    pose: nt,
                    strideLength: wt.stride
                },
                sit: {
                    label: "Sit",
                    duration: 4,
                    loop: !0,
                    frames: 32,
                    pose: ue
                },
                loading: {
                    label: "Loading",
                    duration: 3.2,
                    loop: !0,
                    frames: 32,
                    pose: Ie
                },
                lieDown: {
                    label: "Lie down",
                    duration: 2.1,
                    loop: !1,
                    frames: 32,
                    pose: ht,
                    next: "sleep"
                },
                sleep: {
                    label: "Sleep",
                    duration: 3.6,
                    loop: !0,
                    frames: 32,
                    pose: Dt
                },
                wake: {
                    label: "Wake up",
                    duration: 2.8,
                    loop: !1,
                    frames: 42,
                    pose: Yt,
                    next: "idle"
                },
                pawLeft: {
                    label: "Left paw",
                    duration: .42,
                    loop: !1,
                    frames: 16,
                    pose: K,
                    next: "idle",
                    hit: et,
                    reach: {
                        x: Xt.x,
                        z: Xt.z
                    }
                },
                pawRight: {
                    label: "Right paw",
                    duration: .42,
                    loop: !1,
                    frames: 16,
                    pose: Pe,
                    next: "idle",
                    hit: et,
                    reach: {
                        x: -Xt.x,
                        z: Xt.z
                    }
                },
                pawBoth: {
                    label: "Both paws",
                    duration: .52,
                    loop: !1,
                    frames: 20,
                    pose: He,
                    next: "idle",
                    hit: et,
                    reach: {
                        x: 0,
                        z: Xt.z
                    }
                },
                spinFall: {
                    label: "Spin and fall",
                    duration: 3.6,
                    loop: !1,
                    frames: 48,
                    pose: dn,
                    next: "idle"
                },
                purr360: {
                    label: "Purr and turn",
                    duration: 2.6,
                    loop: !1,
                    frames: 40,
                    pose: yt,
                    next: "idle"
                },
                stretch: {
                    label: "Stretch",
                    duration: 2.8,
                    loop: !0,
                    frames: 24,
                    pose: jt
                },
                meow: {
                    label: "Meow",
                    duration: 1.1,
                    loop: !1,
                    frames: 28,
                    pose: fn,
                    next: "idle"
                },
                roll: {
                    label: "Roll",
                    duration: .64,
                    loop: !0,
                    frames: 24,
                    pose: Qt
                }
            },
            Le = {};
        let Te = "cat";
        for (const n in Vt) {
            const s = Vt[n].pose;
            Vt[n].pose = (v, L) => {
                const N = Le[Te] && Le[Te][n];
                return N ? N(v, L, s) : s(v, L)
            }
        }
        Ye.CatClips = {
            own: Le,
            get animal() {
                return Te
            },
            set animal(n) {
                Te = n
            },
            tools: {
                sin: S,
                cos: q,
                clamp: Ze,
                mix: ge,
                ss: ee,
                frac: H,
                bump: ye,
                win: Ne,
                clone: we,
                over: ze,
                add: rt,
                seq: Wt,
                DEG: l,
                TAU: ve
            },
            clips: Vt,
            scream: zn,
            meowAt: Jt,
            MEOW: Rt,
            stretchAt: ut,
            names: Object.keys(Vt),
            strideLength: {
                walk: Oe.stride,
                run: wt.stride
            }
        }, typeof module < "u" && (module.exports = Ye.CatClips)
    }(typeof globalThis < "u" ? globalThis : window),
    function(Ye) {
        "use strict";
        const _e = typeof require < "u" ? require : null,
            lt = Ye.CatPose || _e("./pose.js"),
            l = () => Ye.CatClips || _e("./clips.js"),
            ve = () => Ye.CatClips || _e("./clips.js"),
            {
                sin: S,
                cos: q,
                sqrt: Ze,
                abs: ge,
                min: ee,
                max: H,
                exp: ye,
                PI: Ne,
                hypot: we,
                atan2: ze,
                sign: rt,
                floor: Wt
            } = Math,
            _t = () => {
                let Re = Ye.CatRig;
                if (!Re && _e) try {
                    Re = _e("./rig.js")
                } catch {}
                return Re && Re.ELEVATION || 22 * Ne / 180
            },
            Zt = Ne * 2,
            on = S(_t()),
            Qe = Math.pow(on, .62),
            Oe = (Re, de, ce) => Re < de ? de : Re > ce ? ce : Re,
            ke = (Re, de, ce) => (ce = Oe((ce - Re) / (de - Re), 0, 1), ce * ce * (3 - 2 * ce)),
            Ee = (Re, de, ce) => Re + (de - Re) * ce,
            $t = Re => Re - Wt(Re),
            wt = lt.wrap,
            Ge = (Re, de) => de * Math.tanh(Re / de),
            nt = -Ne / 4,
            Ae = {
                left: "pawLeft",
                right: "pawRight",
                both: "pawBoth"
            },
            ue = {
                left: ["legFL"],
                right: ["legFR"],
                both: ["legFL", "legFR"]
            },
            Ie = ["legFL", "legFR", "legBL", "legBR"],
            he = {
                tow: .026,
                towMax: 34,
                back: 200,
                backLag: .06,
                lead: [.045, .115],
                look: .12,
                turn: 21,
                turnMax: 17,
                dash: .3,
                jumpPx: 150,
                walkOn: 20,
                walkOff: 9,
                runOn: 185,
                runOff: 130,
                walkRate: 3.5,
                runRate: 4.6,
                stretch: [1.32, 1.8],
                ease: {
                    walk: 2.4,
                    run: 2.9
                },
                stepAt: 9,
                stepMax: 17,
                settleAt: 2.2,
                sitAfter: 1,
                sleepAfter: 2.2,
                faceAfter: .5,
                wakePx: 5,
                runWakePx: 26,
                fastWake: .26,
                hard: {
                    strokes: 4,
                    within: 1,
                    len: 55,
                    speed: 1100,
                    each: 420,
                    even: .25
                },
                soft: {
                    strokes: 3,
                    min: .45,
                    within: 2.6,
                    lenMin: 7,
                    lenMax: 200,
                    durMin: .06,
                    dur: .36,
                    speedMin: 40,
                    speed: 1100,
                    even: .3,
                    grow: 1.5
                },
                straight: 1.27,
                cooldown: 1.2,
                quiet: .35,
                roll: {
                    rate: [1.15, 3],
                    px: [250, 4500],
                    quiet: .16,
                    finish: 3.3,
                    up: .9,
                    demo: 1.6
                },
                touchLift: 44,
                tapMs: 260,
                longPressMs: 480,
                slop: 10
            };
        class Dt {
            constructor() {
                this.reset()
            }
            reset() {
                this.S = [], this.L = null, this.k = null
            }
            add(de, ce, me) {
                const Q = this.L;
                if (!Q) return this.L = {
                    x: de,
                    y: ce,
                    t: me
                }, this.k = {
                    px: de,
                    py: ce,
                    pt: me,
                    ex: de,
                    ey: ce,
                    et: me,
                    path: 0,
                    pathE: 0
                }, !1;
                const te = we(de - Q.x, ce - Q.y),
                    K = this.k;
                if (te < 2.5) return we(K.ex - K.px, K.ey - K.py) < 4 && (K.pt = me), !1;
                this.L = {
                    x: de,
                    y: ce,
                    t: me
                }, K.path += te;
                const Pe = K.ex - K.px,
                    pt = K.ey - K.py,
                    He = we(Pe, pt);
                if (He < 4) return K.ex = de, K.ey = ce, K.et = me, K.pathE = K.path, !1;
                const ft = ((de - K.ex) * Pe + (ce - K.ey) * pt) / He;
                return ft >= 0 ? (K.ex = de, K.ey = ce, K.et = me, K.pathE = K.path, !1) : -ft < H(5, .1 * He) ? !1 : (this.S.push({
                    len: He,
                    dur: H(.004, (K.et - K.pt) / 1e3),
                    path: K.pathE,
                    ux: Pe / He,
                    uy: pt / He,
                    t0: K.pt,
                    t: K.et,
                    mx: (K.ex + K.px) / 2,
                    my: (K.ey + K.py) / 2
                }), this.S.length > 24 && this.S.shift(), this.k = {
                    px: K.ex,
                    py: K.ey,
                    pt: K.et,
                    ex: de,
                    ey: ce,
                    et: me,
                    path: we(de - K.ex, ce - K.ey),
                    pathE: we(de - K.ex, ce - K.ey)
                }, !0)
            }
            chain(de, ce) {
                const me = [];
                for (let Q = this.S.length - 1; Q >= 0; Q--) {
                    const te = this.S[Q],
                        K = me[me.length - 1];
                    if (te.len < de || te.dur > ce || te.path / te.len > he.straight + (te.len < 32 ? 4.5 : 1.5) / te.len || K && (te.ux * K.ux + te.uy * K.uy > -.78 || K.t0 - te.t > 60)) break;
                    me.push(te)
                }
                return me
            }
            read(de) {
                const ce = he.hard,
                    me = he.soft,
                    Q = this.chain(me.lenMin, .6),
                    te = this.k,
                    K = Q.length && de - Q[0].t < 420 ? Q : [],
                    Pe = {
                        kind: null,
                        n: K.length,
                        x: 0,
                        y: 0,
                        len: 0
                    };
                if (!K.length) return Pe;
                const pt = K.slice(0, 2);
                for (const Se of pt) Pe.x += Se.mx / pt.length, Pe.y += Se.my / pt.length, Pe.len = H(Pe.len, Se.len);
                const He = (Se, yt) => Se.reduce((at, G) => at + yt(G), 0),
                    ft = Se => ee(...Se.map(yt => yt.len)) / H(...Se.map(yt => yt.len));
                if (K.length >= ce.strokes) {
                    const Se = K.slice(0, ce.strokes),
                        yt = He(Se, G => G.len),
                        at = He(Se, G => G.dur);
                    if (at <= ce.within && yt / Se.length >= ce.len && yt / at >= ce.speed && Se.every(G => G.len / G.dur >= ce.each) && ft(Se) >= ce.even) return Pe.kind = "hard", Pe
                }
                const We = K.filter(Se => de - Se.t0 < me.within * 1e3 && Se.len <= me.lenMax && Se.dur >= me.durMin);
                if (We.length >= me.strokes && We.length === K.slice(0, We.length).length && We[We.length - 1] === K[We.length - 1]) {
                    const Se = He(We, Lt => Lt.len),
                        yt = He(We, Lt => Lt.dur),
                        at = We.length,
                        G = Lt => He(Lt, Rt => Rt.len) / He(Lt, Rt => Rt.dur),
                        St = We.slice(0, me.strokes),
                        xt = we(St[0].mx - St[St.length - 1].mx, St[0].my - St[St.length - 1].my),
                        dn = H(.03, (te.et - te.pt) / 1e3),
                        ut = we(te.ex - te.px, te.ey - te.py),
                        jt = G(We.slice(0, 2)) > me.grow * G(We.slice(2)) || ut > .6 * We[0].len && ut / dn > me.grow * 1.25 * Se / yt;
                    (de - We[at - 1].t0) / 1e3 >= me.min && yt / at <= me.dur && Se / yt >= me.speedMin && Se / yt < me.speed && G(We.slice(0, 2)) < me.speed && ft(St) >= me.even && xt < 1.1 * Se / at && !jt && (Pe.kind = "soft")
                }
                return Pe
            }
        }
        const ln = {
                "root.yaw": 1,
                "root.roll": 1,
                "root.pitch": 1,
                "head.yaw": 1,
                "tail.phase": 1
            },
            ot = {
                "eyes.phase": 1,
                "fx.phase": 1,
                "spinner.phase": 1,
                "spinner.alpha": 1
            },
            ht = [];
        {
            const Re = lt.rest();
            for (const de in Re)
                for (const ce in Re[de]) ot[de + "." + ce] || ht.push([de, ce, !!ln[de + "." + ce]])
        }
        const At = ht.length,
            Yt = (Re, de) => {
                for (let ce = 0; ce < At; ce++) de[ce] = Re[ht[ce][0]][ht[ce][1]];
                return de
            },
            cn = (Re, de) => {
                const ce = ee(1, de / Re),
                    me = ce * ce * ce,
                    Q = me * ce,
                    te = Q * ce;
                return [1 - 10 * me + 15 * Q - 6 * te, (ce - 6 * me + 8 * Q - 3 * te) * Re]
            },
            et = (Re, de) => {
                for (const ce of de) Re[ce] = Oe(Re[ce], 0, 1)
            };

        function Xt() {
            const Re = ve().clips,
                de = {
                    C: Re
                },
                ce = (te, K, Pe, pt) => {
                    let He = K,
                        ft = 1e9;
                    for (let We = 0; We <= 80; We++) {
                        const Se = Ee(K, Pe, We / 80),
                            yt = Re[te].pose(Se);
                        let at = 0;
                        for (const G of ["pelvis", "chest", "head"])
                            for (const St of ["x", "y", "z"]) at += (yt[G][St] - pt[G][St]) ** 2;
                        at < ft && (ft = at, He = Se)
                    }
                    return He
                };
            de.sitAt = ce("lieDown", 0, .6, Re.sit.pose(0));
            const me = Re.idle.pose(0);
            de.riseAt = .35;
            for (let te = 0; te <= 100; te++)
                if (Re.wake.pose(te / 100).pelvis.y > .8 * me.pelvis.y) {
                    de.riseAt = te / 100;
                    break
                } de.gait = {};
            for (const te of ["walk", "run"]) {
                const Pe = {
                    stride: Re[te].strideLength || (ve().strideLength || {})[te] || 60,
                    mid: {},
                    air: [],
                    down: {}
                };
                for (const He of Ie) Pe.mid[He] = [1e9, -1e9];
                const pt = [];
                for (let He = 0; He < 72; He++) {
                    const ft = Re[te].pose(He / 72);
                    let We = 1e9;
                    for (const Se of Ie) We = ee(We, ft[Se].y), Pe.mid[Se][0] = ee(Pe.mid[Se][0], ft[Se].z), Pe.mid[Se][1] = H(Pe.mid[Se][1], ft[Se].z);
                    pt.push(We > .4)
                }
                for (const He of Ie) Pe.mid[He] = (Pe.mid[He][0] + Pe.mid[He][1]) / 2;
                for (let He = 0; He < 72; He++) {
                    if (!pt[He]) {
                        Pe.air.push(-1);
                        continue
                    }
                    let ft = 0,
                        We = 0;
                    for (; ft < 72 && pt[(He - ft - 1 + 72) % 72];) ft++;
                    for (; We < 72 && pt[(He + We + 1) % 72];) We++;
                    Pe.air.push((ft + .5) / (ft + We + 1))
                }
                Pe.airAt = He => Pe.air[Wt($t(He) * 72) % 72], de.gait[te] = Pe
            }
            const Q = Re.pawLeft;
            return de.hit = Q.hit || .4, de.reach = (Q.reach && Q.reach.z || Re.pawLeft.pose(de.hit).legFL.z) + 1.8, de.spin = (Re.loading.pose(.02).spinner.phase - Re.loading.pose(0).spinner.phase + 1) % 1 / .02 / Re.loading.duration, de.spin0 = Re.loading.pose(0).spinner.phase, de
        }

        function Bn(Re) {
            const de = Object.assign({
                    x: 0,
                    y: 0,
                    scale: 1,
                    reducedMotion: !1,
                    heading: nt
                }, Re),
                ce = Xt(),
                me = ce.C,
                Q = ce.reach;
            let te = de.scale,
                K = !!de.reducedMotion,
                Pe = 1 / 0,
                pt = 1 / 0;
            const He = {
                    state: new Set,
                    hit: new Set,
                    meow: new Set
                },
                ft = (t, i) => {
                    for (const r of [...He[t]]) r(i)
                },
                We = t => t / te,
                Se = t => t / (te * on),
                yt = t => t * te,
                at = t => t * te * on,
                G = {
                    x: de.x,
                    y: de.y,
                    t: null,
                    hist: [],
                    seen: !1
                },
                St = new Dt;
            let xt = 0,
                dn = null,
                ut = 0,
                jt = 0,
                Lt = 0,
                Rt = {
                    n: 0,
                    kind: null
                },
                Jt = !0,
                zn = -1e9,
                fn = -1e9,
                vn = -1e9,
                Qt = null,
                Vt = !1,
                Le = {
                    x: 0,
                    z: 0
                },
                Te = {
                    x: 0,
                    z: 0
                },
                n = de.heading,
                s = 0,
                v = 0,
                L = de.heading;
            Le.x = We(G.x) - Q * S(n), Le.z = Se(G.y) - Q * q(n);
            let N = {
                    x: We(G.x),
                    z: Se(G.y)
                },
                I = null,
                Be = 0,
                pe = !1,
                Xe = 0,
                ne = null,
                Me = null,
                $e = null,
                st = 0,
                $ = "idle",
                Tt = 0,
                mt = 0,
                sn = 0,
                Ln = 0,
                Fn = 0,
                un = 0,
                In = 0,
                tt = 0,
                Bt = {
                    x: G.x,
                    y: G.y
                },
                Je = 0,
                oe = {
                    name: "idle",
                    t: 0
                },
                It = !1,
                Nt = 0,
                ct = 0,
                Kt = 0,
                ie = null,
                bt = [],
                Pt = null,
                en = "idle",
                Ve = null,
                Ce = null;
            const Mt = {
                    d: 0,
                    dir: 1,
                    rate: 0,
                    until: -1e9,
                    demo: -1e9
                },
                tn = new Float64Array(At),
                xn = new Float64Array(At),
                gn = new Float64Array(At),
                Un = new Float64Array(At),
                Vn = new Float64Array(At);
            let Ut = null,
                Rn = 1 / 60,
                Yn = 0,
                En = 0;
            const Xn = {
                    vx: 0,
                    vz: 0,
                    tx: 0,
                    tz: 0,
                    ax: 0,
                    az: 0
                },
                Mn = {
                    x: 0,
                    v: 0
                },
                Ot = {
                    yaw: 0,
                    ex: 0,
                    ey: 0,
                    w: 1
                },
                Ht = {};
            let Cn = null;
            const Gt = t => t === "spinFall" || t === "purr360",
                kn = t => t === "sit" || t === "lieDown" || t === "sleep";

            function qn(t) {
                Ut = {
                    dur: t,
                    t: 0,
                    fresh: !0
                }
            }

            function gt(t, i, r) {
                if (Gt(oe.name) || oe.name === "lieDown") {
                    const c = tn[Nn];
                    n = wt(n + c), L = wt(L + c), xn[Nn] -= c, tn[Nn] = 0, s = 0
                }
                oe = {
                    name: t,
                    t: r || 0
                }, qn(i)
            }
            const Nn = ht.findIndex(t => t[0] === "root" && t[1] === "yaw");

            function Pn(t, i, r) {
                if (!isFinite(t) || !isFinite(i)) return;
                (r == null || !isFinite(r)) && (r = xt), t = Oe(t, 0, Pe), i = Oe(i, 0, pt);
                const c = we(t - G.x, i - G.y),
                    b = G.t == null ? 1e9 : r - G.t;
                b < 0 && (r = G.t);
                const y = c > he.jumpPx && (b > 70 || !G.seen);
                G.x = t, G.y = i, G.t = r, G.seen = !0, y && (Kn(), St.reset(), G.hist.length = 0), G.hist.push({
                    x: t,
                    y: i,
                    t: r
                }), G.hist.length > 400 && G.hist.splice(0, 200), Me && we(t - Me.px, i - Me.py) > 18 && (Me = null), !(y || Me) && St.add(t, i, r) && rn(r)
            }

            function rn(t) {
                const i = Rt = St.read(t);
                i.n >= 2 && (zn = t), i.kind && (oe.name === "spinFall" || Ce || !Jt || t < fn || i.kind === "soft" && (Vt || t < vn || oe.name === "purr360") || (Qt = i.kind === "hard" ? "spinFall" : "purr360", Jt = !1))
            }

            function Kn() {
                const t = we(We(G.x) - Le.x, Se(G.y) - Le.z) - Q;
                I = {
                    v: 0,
                    max: Oe(t / he.dash, 500, 9e3)
                }
            }

            function On(t, i, r) {
                const c = ge(i) >= ge(t) ? +i : +t;
                !c || !isFinite(c) || (Mt.d += Oe(c, -600, 600), Mt.dir = rt(c), Mt.until = H(Mt.until, (r != null && isFinite(r) ? ee(r, xt + 100) : xt) + he.roll.quiet * 1e3))
            }

            function e() {
                St.reset(), Rt = {
                    n: 0,
                    kind: null
                }, G.seen = !1
            }

            function o(t, i, r, c) {
                if (Ae[t] || (t = "left"), isFinite(i) && isFinite(r) && i != null && r != null && Pn(i, r, c), Me = null, $e = null, tt = 0, Bt.x = G.x, Bt.y = G.y, Je = 0, !(oe.name === "spinFall" || Ce && Ce.on)) {
                    if (Pt) {
                        Pt.push(t), Pt.length > 3 && Pt.shift();
                        return
                    }
                    if (I) {
                        f(!0), Pt = [t];
                        return
                    }
                    z(t)
                }
            }

            function f(t) {
                const i = oe.name,
                    r = c => {
                        gt("idle", c), $ = "idle", mt = 0
                    };
                i === "sit" || i === "loading" || i === "roll" || i === "lieDown" && oe.t < ce.sitAt + .12 ? r(.17) : i === "purr360" ? r(.14) : i === "lieDown" || i === "sleep" ? (gt("wake", i === "sleep" ? .05 : .12), oe.full = !t, t && !K && (un = 1)) : i === "wake" && t && oe.full && (oe.t > ce.riseAt ? r(.16) : oe.full = !1)
            }

            function z(t) {
                if (oe.name === "purr360" && gt("idle", .12), (kn(oe.name) || oe.name === "wake" || oe.name === "loading" || oe.name === "roll") && (gt("idle", .13), mt = 0, $ = "idle"), !ie) {
                    ie = {
                        side: t,
                        t: 0,
                        hit: !1
                    }, bt = [];
                    return
                }
                bt.length < 3 ? bt.push(t) : bt[2] = t
            }

            function p(t) {
                if (oe.name === "spinFall") return;
                if (t = t == null || !isFinite(t) ? 1 : Oe(+t, 0, 1), tt = 0, Je = 0, Bt.x = G.x, Bt.y = G.y, ft("meow", {
                        loud: t
                    }), (oe.name === "lieDown" || oe.name === "sleep" || oe.name === "wake") && (gt("idle", .16), mt = 0, $ = "idle"), !Ve) {
                    Ve = {
                        t: 0,
                        clock: 0,
                        loud: t,
                        to: t
                    };
                    return
                }
                const i = l().MEOW,
                    r = l().meowAt;
                if (Ve.to = t, Ve.t > i.down) {
                    const c = r(Ve.t);
                    let b = .05,
                        y = i.up;
                    for (let a = 0; a < 12; a++) {
                        const x = (b + y) / 2;
                        r(x) < c ? b = x : y = x
                    }
                    Ve.t = b
                } else Ve.t > i.up && (Ve.t = i.up)
            }

            function g(t) {
                if (oe.name === "spinFall") return !1;
                t = t || {}, Me = null, ne = null, $e = null, Pt = null, ie = null, bt = [], Je = 0, oe.name !== "idle" && (gt("idle", .16), mt = 0, $ = "idle");
                const i = Ce;
                return Ce = {
                    on: !0,
                    g: i ? i.g : 0,
                    h: t.height || 0,
                    dy: t.dy || 0,
                    off: i ? i.off : 0,
                    t: i ? i.t : 0,
                    until: t.until || 1 / 0,
                    x: 0,
                    z: 0,
                    c: 0,
                    s: 0
                }, !0
            }

            function F() {
                Ce && (Ce.on = !1)
            }

            function T(t) {
                if (Ce && Ce.until < 1 / 0 && F(), !me[t]) return;
                Me = null, I = null, ne = null, $e = null;
                const i = () => {
                        tt = 0, Bt.x = G.x, Bt.y = G.y, Je = 24
                    },
                    r = Object.keys(Ae).find(c => Ae[c] === t);
                if (r) {
                    oe.name !== "spinFall" && (z(r), tt = 0);
                    return
                }
                if (ie = null, bt = [], Pt = null, Gt(t)) {
                    Qt = t, Jt = !1, i();
                    return
                }
                if (t === "meow") {
                    p(1);
                    return
                }
                if (t === "stretch") {
                    i(), g({
                        until: xt + 2400
                    });
                    return
                }
                if (t === "roll") {
                    Mt.dir = 1, Mt.rate = 1800, Mt.demo = xt + he.roll.demo * 1e3, Mt.until = Mt.demo, i();
                    return
                }
                if (t === "loading") {
                    Nt = xt + 4e3, i();
                    return
                }
                if (t === "walk" || t === "run") {
                    const c = t === "run" && !K,
                        b = c ? 135 : 46,
                        y = c ? 340 : 105,
                        a = isFinite(Pe) ? We(Pe / 2) - Le.x : 1,
                        x = isFinite(pt) ? Se(pt / 2) - Le.z : 0,
                        u = a * q(n) - x * S(n) >= 0 ? 1 : -1;
                    if (f(!0), oe.name === "spinFall") return;
                    Me = {
                        t: 0,
                        dur: Zt * b / y,
                        r: b,
                        s: u,
                        yaw: n,
                        x: We(G.x),
                        z: Se(G.y),
                        px: G.x,
                        py: G.y
                    }, i();
                    return
                }
                if (i(), kn(t)) {
                    if (ge(wt(R() - n)) > .05 || oe.name === "spinFall") {
                        oe.name !== "idle" && (gt("idle", .16), mt = 0), $ = "idle", $e = t;
                        return
                    }
                    m(t)
                } else t === "idle" ? (gt("idle", .16), mt = 0, $ = "idle") : (gt(t, .32), oe.full = !0)
            }

            function m(t) {
                $e = null, tt = t === "sleep" ? he.sleepAfter : he.sitAfter, gt(t, t === "lieDown" ? .16 : .32)
            }

            function d() {
                const t = G.hist;
                if (t.length < 2) return {
                    x: 0,
                    y: 0
                };
                const i = H(xt, t[t.length - 1].t),
                    r = i - 50;
                let c = t.length - 1;
                for (; c > 0 && t[c].t > r;) c--;
                let b = t[c];
                if (b.t < r && c + 1 < t.length) {
                    const a = t[c + 1],
                        x = Oe((r - b.t) / H(1, a.t - b.t), 0, 1);
                    b = a.t - b.t > 120 ? a : {
                        x: Ee(b.x, a.x, x),
                        y: Ee(b.y, a.y, x)
                    }
                }
                const y = t[t.length - 1];
                return {
                    x: (y.x - b.x) / .05,
                    y: (y.y - b.y) / .05
                }
            }

            function R() {
                const t = wt(n),
                    i = -1.35,
                    r = -.5,
                    c = a => {
                        const x = yt(We(G.x) - Q * S(a)),
                            u = at(Se(G.y) - Q * q(a));
                        return .06 * H(0, 20 - x / te, x / te - (Pe / te - 20)) + (u > 60 * te && u < pt ? 0 : 50)
                    };
                if (t > i && t < r && !c(t)) return t;
                let b = null,
                    y = 1e9;
                for (let a = -20; a <= 20; a++) {
                    const x = a * Ne / 20,
                        u = ge(wt(x - t)) + 3 * ge(wt(x - Oe(x, i + .25, r - .25))) + c(x);
                    u < y && (y = u, b = x)
                }
                return b
            }

            function M(t, i, r) {
                let c = i.x - Le.x,
                    b = i.z - Le.z,
                    y = we(c, b) || 1e-6;
                const a = we(r.x, r.z * Qe);
                !pe && Be > 7 && a > 110 && !ut && !ne && (pe = !0), pe && (a < 70 || ut || c * r.x + b * r.z > .3 * Q * we(r.x, r.z)) && (pe = !1);
                const x = Ee(he.lead[0], he.lead[1], ke(150, 420, a)) * (1 - ut);
                let u = r.x * x,
                    k = r.z * x;
                const E = we(u, k),
                    V = 1.6 * Q;
                E > V && (u *= V / E, k *= V / E);
                const se = c + u,
                    fe = b + k;
                ne ? L = wt(L + Oe(wt(ne.to - L), -ne.w * t, ne.w * t)) : pe ? L = ze(r.x, r.z) : ut < .3 && we(se, fe) > Ee(.45, .2, ke(150, 420, a)) * Q && (L = ze(se, fe));
                let U = wt(L - n);
                ge(U) > 2.6 && !v && (v = S(n) > 0 ? -1 : 1), ge(U) > 2.4 && v && rt(U) !== v ? U += Zt * v : v = ge(U) > .6 ? rt(U) : 0;
                const X = he.turn,
                    A = X * X * U - 2 * X * s;
                s = Oe(s + A * t, -he.turnMax, he.turnMax), n = wt(n + s * t);
                const Z = Le.x,
                    W = Le.z;
                if (ne) {
                    const h = i.x - Q * S(n) - Le.x,
                        C = i.z - Q * q(n) - Le.z,
                        J = ee(1, 700 * t / (we(h, C) || 1));
                    Le.x += h * J, Le.z += C * J
                } else if (y > Q) {
                    let h = y - Q,
                        C;
                    I ? (I.max = H(I.max, h / .35), I.v = ee(I.v + I.max / .07 * t, I.max, h / .055 + 40), C = H(0, h - I.v * t), C < 5 && (I = null)) : C = ee(h * ye(-t / he.tow), he.towMax), Le.x += c / y * (h - C), Le.z += b / y * (h - C)
                } else I = null;
                if (!ne && !I) {
                    c = i.x - Le.x, b = i.z - Le.z, y = we(c, b) || 1e-6;
                    const h = S(n),
                        C = q(n),
                        J = y < .45 * Q ? 1 : ke(-.1, .7, (c * h + b * C) / y),
                        le = c - Q * h,
                        be = b - Q * C,
                        qe = we(le, be),
                        xe = he.back * (qe / (we(le, be * Qe) || 1)) * J * (1 - .92 * ke(260, 700, a)) * (y < Q + .5 ? 1 : .4) * (pe ? .15 : 1),
                        Ft = ke(4, 13, Be) * (1 - ke(95, 125, a)),
                        _ = r.x * h + r.z * C,
                        Ke = (1 - .85 * Ft * ke(4, 25, -_)) * ee(qe * (1 - ye(-t / he.backLag)), xe * t);
                    if (qe > 1e-6 && (Le.x += le / qe * Ke, Le.z += be / qe * Ke), _ < -4) {
                        Be = ee(60, Be - _ * t * we(h, C * Qe));
                        const dt = r.x * C - r.z * h;
                        (ge(dt) > .3 * a ? Be < 10 : !Xe) && (Xe = ge(dt) > .3 * a ? dt > 0 ? -1 : 1 : h > 0 ? 1 : -1);
                        const zt = ee(5.5 * Ft * -_, 430) * t;
                        Le.x += C * zt * Xe, Le.z -= h * zt * Xe
                    } else Be = H(0, Be - 40 * t - H(0, _) * t), Be || (Xe = 0)
                }
                Te.x = (Le.x - Z) / t, Te.z = (Le.z - W) / t
            }

            function w(t) {
                let i = 0,
                    r = 1e9;
                const c = q(n),
                    b = S(n);
                for (let y = 0; y < 24; y++) {
                    const a = me[t].pose(y / 24);
                    let x = 0;
                    for (const u of Ie) {
                        const k = Ht[u];
                        if (!k) return 0;
                        const E = k.x - Le.x,
                            V = k.z - Le.z,
                            se = E * b + V * c;
                        x += (se - a[u].z) ** 2 + 2 * (k.y - a[u].y) ** 2
                    }
                    x < r && (r = x, i = y / 24)
                }
                return i
            }

            function O(t, i) {
                if (t = Oe(+t || 0, 0, .05), xt = i != null && isFinite(i) ? i : xt + t * 1e3, t < 1e-4) {
                    if (Cn) return Cn;
                    t = 1e-4
                }
                const r = d(),
                    c = we(r.x, r.y),
                    b = we(G.x - Bt.x, G.y - Bt.y);
                tt += t;
                const y = H(Je, oe.name === "sleep" || oe.name === "lieDown" ? he.wakePx : kn(oe.name) ? 3.5 : 2.5),
                    a = b > y;
                if (Rt.n && xt - zn > he.quiet * 1e3 && (Rt = {
                        n: 0,
                        kind: null
                    }), xt - zn > he.quiet * 1e3 && xt > fn && !Gt(oe.name) && (Jt = !0, Vt = !1), Ce && (tt = 0, xt > Ce.until && F()), Qt) {
                    const Y = Qt;
                    Qt = null, Y === "purr360" && oe.name === "spinFall" || (ie = null, bt = [], Pt = null, ne = null, Me = null, I = null, gt(Y, .1), oe.hx = ut > 0 ? jt : N.x, oe.hz = ut > 0 ? Lt : N.z, oe.len = We(Rt.len || 40), Y === "purr360" && (Jt = !0, oe.far = 0), Vt = !0)
                }
                t > 0 && (Mt.rate += ((xt < Mt.demo ? 1800 : ge(Mt.d) / t) - Mt.rate) * (1 - ye(-t / .14))), Mt.d = 0;
                const x = xt < Mt.until;
                if (x && oe.name !== "roll" && oe.name !== "spinFall" && !ie && !Pt && !Ce) {
                    Me = null, ne = null, $e = null, gt("roll", .15), oe.v = 0, oe.sum = 0;
                    const Y = 65 * Ne / 180 * (S(n) > 0 ? 1 : -1);
                    !I && st < he.walkOn && (ne = {
                        to: Y,
                        w: 260 / Q
                    })
                }
                const u = oe,
                    k = me[u.name],
                    E = K && Gt(u.name) ? 1.5 : k.duration;
                if (u.name === "spinFall") u.t += t / E, tt = 0, Bt.x = G.x, Bt.y = G.y, u.t >= 1 && (gt("idle", .12), $ = "idle", mt = 0, fn = xt + he.cooldown * 1e3, Jt = !1, we(We(G.x) - Le.x, Se(G.y) - Le.z) > Q + 30 && Kn());
                else if (u.name === "purr360") {
                    u.t += t / E, tt = 0, Bt.x = G.x, Bt.y = G.y, u.far = we(We(G.x) - u.hx, Se(G.y) - u.hz) > H(80, u.len * 1.2) ? u.far + t : 0;
                    const Y = u.far > .14;
                    (u.t >= 1 || Y) && (gt("idle", Y ? .14 : .1), $ = "idle", mt = 0, vn = xt + he.cooldown * 1e3)
                } else if (u.name === "wake") {
                    const Y = !u.full;
                    u.t += t / (Y ? he.fastWake / ce.riseAt : k.duration), u.full && (b > H(he.runWakePx, Je) || c > 260 && b > Je + 8) && f(!0), (Y ? u.t >= ce.riseAt : u.t >= 1) && (gt("idle", Y ? .18 : .05), $ = "idle", mt = 0, tt = 0, Bt.x = G.x, Bt.y = G.y, Je = 0)
                } else if (kn(u.name)) u.t += t / k.duration, a || It && !ie ? f(b > he.runWakePx || c > 260 || It) : u.name === "lieDown" && u.t >= 1 ? gt("sleep", .05) : u.name === "sit" && tt > he.sleepAfter && gt("lieDown", .12, ce.sitAt);
                else if (u.name === "loading") u.t += t / k.duration;
                else if (u.name === "roll") {
                    const Y = he.roll;
                    tt = 0;
                    const Ue = x ? Mt.dir * Ee(Y.rate[0], Y.rate[1], ke(Y.px[0], Y.px[1], Mt.rate)) : (rt(u.v) || 1) * H(ge(u.v), Y.finish);
                    u.v += (Ue - u.v) * (1 - ye(-t / .07));
                    const ae = u.t - Y.up;
                    u.t += u.v * t, u.sum += ge(u.v) * t;
                    const Fe = u.t - Y.up,
                        De = Wt(ae) !== Wt(Fe) || K;
                    !x && De && (u.sum > .6 || K) && (u.t = K ? u.t : Y.up, gt("idle", .26), $ = "idle", mt = 0, Bt.x = G.x, Bt.y = G.y, Je = 0)
                }
                const V = tt;
                a && oe.name !== "wake" && (tt = 0, Bt.x = G.x, Bt.y = G.y, Je = 0, ne && b > 0 && (ne = null)), (ie || I || Me) && (tt = ee(tt, .05));
                const se = It || xt < Nt,
                    fe = !Ce && Rt.n >= 2 && !Gt(oe.name) && !Me;
                Ce && (Ce.off += ((Ce.on ? Ce.dy : 0) - Ce.off) * (1 - ye(-t / .06)));
                const U = We(G.x),
                    X = Se(G.y + (Ce ? Ce.off : 0));
                let A = {
                        x: r.x / te,
                        z: r.y / (te * on)
                    },
                    Z = {
                        x: U,
                        z: X
                    };
                if (fe) {
                    const Y = We(Rt.x),
                        Ue = Se(Rt.y);
                    ut < .02 && (jt = Y, Lt = Ue), jt += (Y - jt) * (1 - ye(-t / .1)), Lt += (Ue - Lt) * (1 - ye(-t / .1)), we(U - jt, X - Lt) > We(Rt.len) * 1.25 + 40 && (Rt = {
                        n: 0,
                        kind: null
                    })
                }
                if (ut += ((fe ? 1 : 0) - ut) * (1 - ye(-t / .05)), ut < .003 && (ut = 0), ut && (Z.x = Ee(Z.x, jt, ut), Z.z = Ee(Z.z, Lt, ut), A.x *= 1 - ut, A.z *= 1 - ut), oe.name === "purr360" && (Z.x = oe.hx, Z.z = oe.hz, A.x = A.z = 0), Me) {
                    Me.t += t;
                    const Y = ee(1, Me.t / Me.dur),
                        Ue = (Y - S(Zt * Y) / Zt * .35) * Zt,
                        ae = Me,
                        Fe = ae.x + ae.s * ae.r * q(ae.yaw),
                        De = ae.z - ae.s * ae.r * S(ae.yaw),
                        it = ae.yaw - ae.s * Ne / 2,
                        qt = it + ae.s * Ue,
                        kt = {
                            x: Fe + ae.r * S(qt),
                            z: De + ae.r * q(qt)
                        };
                    A = {
                        x: (kt.x - N.x) / t,
                        z: (kt.z - N.z) / t
                    }, Z = kt, Y >= 1 && (Me = null)
                }
                if ($e && (a || oe.name !== "idle") && ($e = null), $e && !ne && we(U - Le.x - Q * S(n), X - Le.z - Q * q(n)) < 6) {
                    const Y = R();
                    ge(wt(Y - n)) > .05 ? ne = {
                        to: Y,
                        w: 150 / Q
                    } : m($e)
                }
                const W = oe.name === "idle" && !Ce && !ie && !I && !ut && $ === "idle" && !$e;
                if (W && !ne && !Gt(oe.name) && tt > (se ? .2 : he.faceAfter)) {
                    const Y = R();
                    ge(wt(Y - n)) > .25 && (ne = {
                        to: Y,
                        w: 95 / Q
                    })
                }
                if (W && !ne && Ve && Ve.t < .5 && q(n) < .45 && (ne = {
                        to: R(),
                        w: 330 / Q
                    }), ne && (ge(wt(ne.to - n)) < .03 || ie) && (ne = null), oe.name === "spinFall" && oe.t > .05 && oe.t < .4 && (n = wt(n + wt(nt - n) * ee(1, t / (.4 - oe.t) / me.spinFall.duration)), L = n), oe.name !== "spinFall" && !kn(oe.name) && !(oe.name === "wake" && oe.full)) {
                    const Y = H(1, Math.ceil(t / .006)),
                        Ue = t / Y;
                    let ae = 0,
                        Fe = 0;
                    for (let De = 1; De <= Y; De++) M(Ue, {
                        x: Ee(N.x, Z.x, De / Y),
                        z: Ee(N.z, Z.z, De / Y)
                    }, A), ae += Te.x / Y, Fe += Te.z / Y;
                    Te.x = ae, Te.z = Fe
                } else Te.x = Te.z = 0, s *= ye(-t / .05);
                N = Z;
                const h = q(n),
                    C = S(n),
                    J = we(C, h * .72),
                    le = Te.x * C + Te.z * h,
                    be = we(Te.x, Te.z);
                if (st += (we(le, .45 * (Te.x * h - Te.z * C)) - st) * (1 - ye(-t / .045)), Pt) {
                    const Y = we(U - Le.x, X - Le.z) - Q,
                        Ue = I ? Y / H(I.v, 1) : 0;
                    if (!I || Ue < .07) {
                        const ae = Pt;
                        Pt = null;
                        for (const Fe of ae) z(Fe)
                    }
                }
                const qe = st * J;
                if (oe.name === "idle") {
                    const Y = $;
                    Ce && $ === "run" && ($ = "walk"), sn = qe < he.walkOff ? sn + t : 0, K ? $ = qe > he.walkOn ? "walk" : sn > .05 ? "idle" : $ : $ === "run" ? qe < he.runOff && ($ = qe < he.walkOn ? "idle" : "walk") : qe > he.runOn && !Ce && (Ln += t) > .07 * (1 - ke(190, 290, qe)) ? $ = "run" : $ === "walk" ? sn > .05 && ($ = "idle") : qe > he.walkOn && !ne && ($ = "walk"), qe <= he.runOn && (Ln = 0), $ !== Y && ($ === "idle" ? (mt = 0, qn(.17)) : (Tt = w($), qn(Y === "idle" ? .13 : .11))), $ === "idle" && (mt += t / me.idle.duration)
                }
                let xe = 1;
                Fn = 0;
                let Ft = 0;
                if (oe.name === "idle" && $ !== "idle") {
                    const Y = ce.gait[$],
                        Ue = $ === "walk" ? he.walkRate : he.runRate,
                        ae = Ee(he.stretch[0], he.stretch[1], h ** 4);
                    xe = Oe(st / (Y.stride * he.ease[$]), 1, ae);
                    let Fe = (ge(le) > .4 * be ? le : 0) / (Y.stride * xe);
                    const De = Ue * 1.02;
                    if (Fn = $ === "run" || K ? ke(1, 1.25, ge(Fe) / De) : 0, $ === "run" && Fn > 0) {
                        const it = Oe(ge(Fe) / De, 1, 4),
                            qt = Y.airAt(Tt);
                        Fe = rt(Fe) * (qt >= 0 ? Ee(De, 2.7, ke(1, 2, it)) : De * Ee(1, 1.45, ke(1, 2, it))), Ft = qt >= 0 ? S(Ne * qt) * 9 * ke(1, 2.4, it) : 0
                    } else Fe = Oe(Fe, -De, De);
                    $ === "run" && ge(Fe) < 1.6 && (Fe = Fe < -.3 ? Fe : 1.6), Tt = $t(Tt + Fe * t)
                }
                if (In += (Ft - In) * (1 - ye(-t / .03)), oe.name === "idle" && !ie && !Pt && !I && !Me && !ne && !ut && $ === "idle" && !$e && (W || K) && (se ? tt > .22 && gt("loading", .3) : tt > he.sitAfter && gt("sit", .34)), oe.name === "loading") {
                    if (a) gt("idle", .16), $ = "idle", mt = 0;
                    else if (!se) {
                        const Y = oe.t;
                        gt("sit", .2, Y % 1), tt = H(tt, he.sitAfter)
                    }
                }
                let _;
                const Ke = oe.name;
                if (Ke === "idle") {
                    if ($ === "idle") _ = me.idle.pose(K ? 0 : $t(mt));
                    else if (K && Fn > 0) _ = me.idle.pose(0);
                    else if (_ = me[$].pose(Tt), xe > 1)
                        for (const Y of Ie) _[Y].z = ce.gait[$].mid[Y] + (_[Y].z - ce.gait[$].mid[Y]) * xe
                } else K && Ke === "roll" ? _ = me.roll.pose(.86) : K && Gt(Ke) ? (_ = me[Ke].pose(Ke === "spinFall" ? .74 : .5), Ke === "purr360" && (_.root.yaw = 0)) : _ = me[Ke].pose(me[Ke].loop ? $t(oe.t) : ee(1, oe.t), n);
                if (ie && B(_, t), Ce) {
                    const Y = !I && we(U - Le.x, X - Le.z) < Q + 34;
                    if (Ce.t += t, Ce.g += ((Ce.on && Y && Ke === "idle" ? 1 : 0) - Ce.g) * (1 - ye(-t / .075)), Ke === "spinFall" || !Ce.on && Ce.g < .01) Ce = null;
                    else {
                        const Ue = l().stretchAt(K ? 0 : $t(Ce.t / me.stretch.duration), Ce.h),
                            ae = Ce.g;
                        for (const [Fe, De] of [
                                ["pelvis", .85],
                                ["chest", .9],
                                ["head", .9],
                                ["earL", 1],
                                ["earR", 1],
                                ["tail", .9]
                            ])
                            for (const it in _[Fe]) _[Fe][it] = Ee(_[Fe][it], Ue[Fe][it], ae * De);
                        for (const Fe of ["legBL", "legBR"]) _[Fe].z += -5 * ae;
                        for (const Fe of ["legFL", "legFR"])
                            for (const De in _[Fe]) _[Fe][De] = Ee(_[Fe][De], Ue[Fe][De], ae)
                    }
                }
                Ve && (Ve.t += t / me.meow.duration, Ve.clock += t, Ve.loud += (Ve.to - Ve.loud) * (1 - ye(-t / .05)), tt = ee(tt, .1), Ve.t >= 1 || Ke === "spinFall" ? Ve = null : l().scream(_, l().meowAt(Ve.t), Ve.loud, K ? 0 : Ve.clock));
                const dt = ie ? ue[ie.side] : Ce && Ce.g > .02 ? ue.both : [];
                if (Yt(_, gn), Ut) {
                    if (Ut.fresh) {
                        Ut.fresh = !1;
                        for (let ae = 0; ae < At; ae++) {
                            let Fe = tn[ae] - gn[ae],
                                De = tn[ae] - xn[ae];
                            ht[ae][2] && (Fe = wt(Fe), De = wt(De)), De /= Rn;
                            const it = 3 * ge(Fe) / Ut.dur;
                            Un[ae] = Fe, Vn[ae] = De * Fe > 0 ? rt(De) * ee(ge(De), it * .5) : rt(De) * ee(ge(De), it)
                        }
                    }
                    Ut.t += t;
                    const Y = cn(Ut.dur, Ut.t),
                        Ue = cn(Ut.dur * 1.6, Ut.t);
                    for (let ae = 0; ae < At; ae++) {
                        const Fe = ht[ae][0] === "tail" ? Ue : Y;
                        gn[ae] += Un[ae] * Fe[0] + Vn[ae] * Fe[1]
                    }
                    for (let ae = 0; ae < At; ae++) _[ht[ae][0]][ht[ae][1]] = gn[ae];
                    et(_.fx, ["zzz", "hearts", "stars", "impactL", "impactR", "purr", "meow", "loud"]), et(_.eyes, ["open", "happy", "dizzy"]);
                    for (const ae of Ie) _[ae].curl = Oe(_[ae].curl, 0, 1), _.root.roll || (_[ae].y = H(_[ae].y, 0));
                    Ut.t >= Ut.dur * 1.6 && (Ut = null)
                }
                xn.set(tn), tn.set(gn), Rn = t, Yn = {
                    sleep: 1,
                    spinFall: 1,
                    purr360: 1
                } [Ke] ? _.fx.phase : $t(Yn + t * .35), _.fx.phase = Yn, Ke === "spinFall" ? En = _.eyes.phase : _.eyes.phase = En, Kt += ((se ? 1 : 0) - Kt) * (1 - ye(-t / .06)), Kt < .004 ? (Kt = 0, ct = 0) : ct += t * ce.spin, _.spinner.alpha = ee(1, Kt * 1.02), _.spinner.phase = $t(ce.spin0 + ct), re(_, t, A, U, X, c), un = H(0, un - t / .3);
                const Ct = K ? 0 : 4.5 * ke(9, 15, ge(s)) * (Ke === "idle" ? 1 : 0),
                    vt = K ? 0 : In + 11 * S(Ne * un) + Ct;
                vt > 0 && (_.root.y += vt, _.shadow.scale *= 1 - .012 * vt, _.shadow.alpha *= 1 - .015 * vt), j(_, t, Ke, dt, vt), _.root.yaw += n;
                const je = Ke === "spinFall" ? Ke : ie ? Ae[ie.side] : Ce && Ce.on ? "stretch" : Ve ? "meow" : Ke === "purr360" || Ke === "roll" ? Ke : se ? "loading" : Ke === "idle" ? ne ? "walk" : $ : Ke;
                if (Cn = {
                        pose: _,
                        x: yt(Le.x),
                        y: at(Le.z),
                        scale: te,
                        state: je,
                        hotspot: {
                            x: G.x,
                            y: G.y
                        },
                        grip: Ce && Ce.g > .02 ? {
                            x: yt(Ce.x),
                            y: at(Ce.z),
                            g: Ce.g,
                            on: Ce.on
                        } : null,
                        away: we(yt(Le.x + Q * S(n)) - G.x, at(Le.z + Q * q(n)) - G.y)
                    }, je !== en) {
                    const Y = en;
                    en = je, ft("state", {
                        state: je,
                        prev: Y
                    })
                }
                return ie && ie.now && (ie.now = !1, ft("hit", {
                    side: ie.side,
                    x: G.x,
                    y: G.y
                })), Cn
            }

            function B(t, i) {
                const r = () => Ae[ie.side],
                    c = bt.length ? 1.7 : 1;
                if (ie.t += i / me[r()].duration * (ie.t < ce.hit ? c : c * 1.25), ie.t >= ce.hit && !ie.hit && (ie.hit = !0, ie.now = !0, ie.hx = N.x, ie.hz = N.z), bt.length && ie.hit && !ie.now && ie.t > ce.hit + .08 && (ie = {
                        side: bt.shift(),
                        t: .1,
                        hit: !1,
                        chained: !0
                    }, qn(.07)), ie.t >= 1) {
                    ie = null, tt = 0;
                    return
                }
                const b = me[r()],
                    y = b.pose(ie.t, n),
                    a = b.pose(0, n),
                    x = ue[ie.side],
                    u = $ === "idle" ? 0 : 1;
                ie.mv = ie.mv == null ? u : ie.mv + (u - ie.mv) * (1 - ye(-i / .05));
                const k = (ie.chained ? 1 : ke(0, .1, ie.t)) * (1 - ke(.76, 1, ie.t)),
                    E = ie.mv;
                for (const V in y) {
                    if (V === "spinner" || V === "shadow") continue;
                    if (x.includes(V)) {
                        for (const fe in y[V]) t[V][fe] = Ee(t[V][fe], y[V][fe], k);
                        continue
                    }
                    const se = V === "fx" ? 1 : Ie.includes(V) ? 1 - E : V === "pelvis" ? 1 - .55 * E : V === "root" ? 1 - .6 * E : V === "chest" ? 1 - .3 * E : 1 - .15 * E;
                    for (const fe in y[V]) V === "fx" && fe === "phase" || (t[V][fe] += (y[V][fe] - a[V][fe]) * se)
                }
            }

            function re(t, i, r, c, b, y) {
                const a = oe.name,
                    x = a === "idle" && !K,
                    u = Xn;
                Ot.w += ((x ? 1 : a === "sit" || a === "loading" ? .25 : 0) - Ot.w) * (1 - ye(-i / .09));
                const k = i / 4;
                for (let xe = 0; xe < 4; xe++) u.vx += (Te.x - u.vx) * (1 - ye(-k / .03)), u.vz += (Te.z - u.vz) * (1 - ye(-k / .03)), u.ax += ((u.vx - u.tx) * 300 - u.ax * 17) * k, u.az += ((u.vz - u.tz) * 300 - u.az * 17) * k, u.tx += u.ax * k, u.tz += u.az * k, Mn.v += ((Oe(s, -9, 9) * .075 - Mn.x) * 210 - Mn.v * 13) * k, Mn.x += Mn.v * k;
                if (K) return;
                const E = q(n),
                    V = S(n),
                    se = u.tx - u.vx,
                    fe = u.tz - u.vz,
                    U = Ot.w,
                    X = Ge((se * V + fe * E) * .02, 6) * U,
                    A = Ge((se * E - fe * V) * .016, 4) * U;
                t.pelvis.z += X * .4, t.chest.z += X * .8, t.head.z += X * 1.35, t.head.y -= ge(X) * .3, t.chest.y -= ge(X) * .15, t.head.pitch += X * .022, t.pelvis.x += A * .3, t.chest.x += A * .6, t.head.x += A * 1.1, t.head.roll -= A * .02, t.earL.pitch += H(0, -X) * .02, t.earR.pitch += H(0, -X) * .02;
                const Z = Ge(Mn.x, .75) * U;
                t.tail.side -= Z * .6, t.tail.curlSide -= Z * 1.5, t.tail.curlUp += Ge(X * .05, .3);
                const W = c + r.x * he.look - Le.x,
                    h = b + r.z * he.look - Le.z,
                    C = we(W, h);
                let J = 0,
                    le = 0,
                    be = 0;
                if (x && C > .5 * Q) {
                    const xe = wt(ze(W, h) - n);
                    J = Oe(xe, -.85, .85) * (ge(xe) > 2.6 ? .3 : 1), le = Oe(xe * 1.4, -1, 1), be = -Oe((Q - C) / Q, 0, .6) + .35 * (ie ? 1 : 0) * -1
                }
                const qe = 1 - ye(-i / .055);
                Ot.yaw += (J * .8 - Ot.yaw) * qe, Ot.ex += (le - Ot.ex) * qe, Ot.ey += (be - Ot.ey) * qe, t.head.yaw += Ot.yaw * U, t.head.roll -= Ot.yaw * .12 * U, t.eyes.lookX = Oe(t.eyes.lookX + Ot.ex * U, -1, 1), t.eyes.lookY = Oe(t.eyes.lookY + Ot.ey * U, -1, 1)
            }

            function j(t, i, r, c, b) {
                const y = n + t.root.yaw,
                    a = q(y),
                    x = S(y),
                    u = Le.x + t.root.x,
                    k = Le.z + t.root.z,
                    E = r === "idle" || r === "sit" || r === "loading",
                    V = b > 1.2 || !E,
                    se = Ie.filter(J => Ht[J] && Ht[J].step),
                    fe = st < 14 && ge(s) < .6,
                    U = we(Te.x, Te.z * Qe) + ge(s) * 20,
                    X = Oe(.17 - U * 2e-4, .09, .17),
                    A = [];
                for (const J of Ie) {
                    const le = t[J],
                        be = u + le.x * a + le.z * x,
                        qe = k - le.x * x + le.z * a,
                        xe = Ht[J] || (Ht[J] = {
                            x: be,
                            z: qe,
                            y: le.y,
                            rx: 0,
                            rz: 0,
                            h: 0,
                            step: null,
                            down: !0
                        });
                    if (xe.bx = be, xe.bz = qe, xe.curl = le.curl, xe.by = le.y, V || le.y > .9 || c.includes(J)) {
                        xe.step = null, xe.down = !1;
                        const _ = ye(-i / (c.includes(J) ? .03 : V ? .05 : .04));
                        xe.rx *= _, xe.rz *= _, xe.h *= _
                    } else if (xe.step) {
                        const _ = xe.step;
                        _.u = ee(1, _.u + i / _.dur);
                        const Ke = ke(0, 1, _.u),
                            dt = _.tx == null ? 1 : 1 - ke(.35, .7, _.u),
                            zt = be + Oe(Te.x * _.dur * .6, -14, 14),
                            Ct = qe + Oe(Te.z * _.dur * .6, -14, 14);
                        _.tx = dt === 1 ? zt : Ee(_.tx, zt, dt), _.tz = dt === 1 ? Ct : Ee(_.tz, Ct, dt), xe.rx = Ee(_.x, _.tx, Ke) - be, xe.rz = Ee(_.z, _.tz, Ke) - qe, xe.h = _.h * S(Ne * _.u), xe.curl = H(xe.curl, .5 * S(Ne * _.u)), _.u >= 1 && (xe.step = null, xe.down = !0, xe.h = 0)
                    } else {
                        if (xe.down ? (xe.rx = xe.x - be, xe.rz = xe.z - qe) : xe.down = !0, xe.h *= ye(-i / .03), Fn > 0 && $ !== "idle") {
                            const _ = ye(-i / .05 * Fn);
                            xe.rx *= _, xe.rz *= _
                        }
                        A.push([we(xe.rx, xe.rz * Qe), J, xe])
                    }
                }
                A.sort((J, le) => le[0] - J[0]);
                const Z = {
                        legFL: "legFR",
                        legFR: "legFL",
                        legBL: "legBR",
                        legBR: "legBL"
                    },
                    W = fe && $ === "idle" ? he.settleAt : he.stepAt,
                    h = he.stepMax * ($ === "run" ? 1.4 : 1);
                let C = se.length;
                for (const [J, le, be] of A)(J > h || J > W && C < 2 && !Ht[Z[le]].step) && (be.step = {
                    u: 0,
                    dur: J > h ? X * .75 : X,
                    x: be.x,
                    z: be.z,
                    h: Oe(3 + J * .35, 3, 9)
                }, C++);
                for (const J of Ie) {
                    const le = Ht[J],
                        be = t[J];
                    let qe = le.bx + le.rx,
                        xe = le.bz + le.rz,
                        Ft = 0;
                    if (Ce && !ie && c.includes(J)) {
                        const dt = q(n),
                            zt = S(n),
                            Ct = Ce.g;
                        let vt = N.x - (Le.x + Q * zt),
                            je = N.z - (Le.z + Q * dt);
                        const Y = we(vt, je),
                            Ue = 26;
                        Y > Ue && (vt *= Ue / Y, je *= Ue / Y), Ce.x = Le.x + Q * zt + vt, Ce.z = Le.z + Q * dt + je, qe += vt * Ct, xe += je * Ct, t.chest.x += (vt * dt - je * zt) * .15 * Ct, t.chest.z += (vt * zt + je * dt) * .15 * Ct
                    } else if (c.includes(J)) {
                        const dt = me[Ae[ie.side]],
                            zt = dt.pose(ce.hit, n)[J],
                            Ct = {
                                x: c.length > 1 ? 0 : zt.x,
                                z: zt.z
                            },
                            vt = .25 / c.length,
                            je = ke(.12, ce.hit, ie.t) * (1 - ke(.56, .86, ie.t)),
                            Y = q(n),
                            Ue = S(n),
                            ae = Ct.z + 1.8,
                            Fe = ie.hit ? ie.hx : N.x,
                            De = ie.hit ? ie.hz : N.z;
                        let it = Fe - (Le.x + Ct.x * Y + ae * Ue),
                            qt = De - (Le.z - Ct.x * Ue + ae * Y);
                        const kt = we(it, qt),
                            Et = 26;
                        kt > Et && (it *= Et / kt, qt *= Et / kt), ie.cx = it * je, ie.cz = qt * je, qe += ie.cx, xe += ie.cz, Ft = 0, t.chest.x += (ie.cx * Y - ie.cz * Ue) * vt, t.chest.z += (ie.cx * Ue + ie.cz * Y) * vt, le.lx = qe, le.lz = xe, le.wasHit = !0
                    } else le.wasHit && (le.wasHit = !1);
                    le.x = qe, le.z = xe, le.y = be.y + le.h + Ft;
                    const _ = qe - u,
                        Ke = xe - k;
                    be.x = _ * a - Ke * x, be.z = _ * x + Ke * a, be.y = le.y, be.curl = le.curl
                }
            }
            const P = {
                pointerMove: Pn,
                press: o,
                scroll: On,
                meow: p,
                grab: g,
                drop: F,
                trigger: T,
                update: O,
                pointerLeave: e,
                setLoading(t) {
                    It = !!t, t || (Nt = 0)
                },
                setBounds(t, i) {
                    Pe = t > 0 ? t : 1 / 0, pt = i > 0 ? i : 1 / 0;
                    const r = Oe(G.x, 0, Pe),
                        c = Oe(G.y, 0, pt);
                    (r !== G.x || c !== G.y) && (G.x = r, G.y = c, G.hist.length = 0, St.reset(), Kn())
                },
                setScale(t) {
                    if (!(t > 0) || t === te) return;
                    const i = We(G.x),
                        r = Se(G.y);
                    te = t;
                    const c = We(G.x) - i,
                        b = Se(G.y) - r;
                    Le.x += c, Le.z += b, N.x += c, N.z += b, jt += c, Lt += b, oe.hx != null && (oe.hx += c, oe.hz += b), Ce && (Ce.x += c, Ce.z += b), Me && (Me.x += c, Me.z += b), ie && ie.hx != null && (ie.hx += c, ie.hz += b);
                    for (const y in Ht) {
                        const a = Ht[y];
                        a.x += c, a.z += b, a.step && (a.step.x += c, a.step.z += b, a.step.tx != null && (a.step.tx += c, a.step.tz += b))
                    }
                },
                setReducedMotion(t) {
                    K !== !!t && (K = !!t, qn(.15))
                },
                on(t, i) {
                    return He[t] ? (He[t].add(i), () => He[t].delete(i)) : () => {}
                },
                attach: D,
                get state() {
                    return en
                },
                _: {
                    TUNE: he,
                    facts: ce,
                    get feet() {
                        return Ht
                    },
                    get root() {
                        return Le
                    },
                    get yaw() {
                        return n
                    },
                    get gait() {
                        return $
                    },
                    get hold() {
                        return ut
                    },
                    get speed() {
                        return st
                    }
                }
            };
            return Yt(me.idle.pose(0), tn), xn.set(tn), P;

            function D(t, i) {
                const r = t || window,
                    c = r.document || r.ownerDocument || r,
                    b = [],
                    y = Object.assign({
                        touchLift: he.touchLift
                    }, i),
                    a = (h, C, J, le) => {
                        h.addEventListener(C, J, le), b.push(() => h.removeEventListener(C, J, le))
                    },
                    x = h => h.timeStamp > 0 ? h.timeStamp : performance.now(),
                    u = new Map;
                let k = null,
                    E = null,
                    V = 0,
                    se = -1e9;
                const fe = (h, C, J) => {
                        J - se < 60 || (se = J, o("right", h, C, J))
                    },
                    U = (h, C) => {
                        const J = h.getCoalescedEvents ? h.getCoalescedEvents() : null;
                        if (J && J.length)
                            for (const le of J) C(le);
                        else C(h)
                    };
                a(r, "pointermove", h => {
                    if (h.pointerType !== "touch") {
                        U(h, J => Pn(J.clientX, J.clientY, x(J)));
                        return
                    }
                    const C = u.get(h.pointerId);
                    if (C) {
                        if (E) {
                            const J = C.x - h.clientX,
                                le = C.y - h.clientY;
                            C.x = h.clientX, C.y = h.clientY, !E.moved && we(C.x - C.x0, C.y - C.y0) > he.slop && (E.moved = !0), E.moved && On(J, le, x(h));
                            return
                        }
                        C === k && (C.x = h.clientX, C.y = h.clientY, !C.drag && we(C.x - C.x0, C.y - C.y0) > he.slop && (C.drag = !0, clearTimeout(V)), C.drag && U(h, J => Pn(J.clientX, J.clientY - y.touchLift, x(J))))
                    }
                }, {
                    passive: !0
                }), a(r, "pointerdown", h => {
                    if (h.pointerType !== "touch") {
                        h.button === 2 || h.button === 0 && h.ctrlKey ? fe(h.clientX, h.clientY, x(h)) : h.button === 1 ? o("both", h.clientX, h.clientY, x(h)) : h.button === 0 && o("left", h.clientX, h.clientY, x(h));
                        return
                    }
                    const C = {
                        x0: h.clientX,
                        y0: h.clientY,
                        x: h.clientX,
                        y: h.clientY,
                        t: x(h),
                        drag: !1,
                        done: !1
                    };
                    u.set(h.pointerId, C), clearTimeout(V), u.size === 1 ? (k = C, V = setTimeout(() => {
                        k !== C || C.drag || (Pn(C.x, C.y - y.touchLift, performance.now()), V = setTimeout(() => {
                            k === C && !C.drag && !C.done && (C.done = !0, fe(C.x, C.y - y.touchLift, performance.now()))
                        }, he.longPressMs - 160))
                    }, 160)) : u.size === 2 && k && !k.drag && !k.done && C.t - k.t < 300 ? (k.done = C.done = !0, E = {
                        x: k.x,
                        y: k.y,
                        moved: !1
                    }) : u.size === 3 && E && !E.moved && (E.three = !0)
                }), a(c, "keydown", h => {
                    const C = /Volume(Up|Down|Mute)$/.exec(h.key || "") || /Volume(Up|Down|Mute)$/.exec(h.code || "");
                    C && p(C[1] === "Up" ? 1 : 0)
                }), a(r, "mousedown", h => {
                    h.button === 1 && h.preventDefault()
                }), a(r, "pointerup", h => {
                    const C = u.get(h.pointerId);
                    if (C) {
                        if (u.delete(h.pointerId), E) {
                            E.moved || (E.moved = !0, E.three ? o("both", E.x, E.y, x(h)) : fe(E.x, E.y, x(h))), u.size || (E = k = null);
                            return
                        }
                        C === k && (clearTimeout(V), k = null, !C.drag && !C.done && x(h) - C.t < he.longPressMs && o("left", C.x, C.y, x(h)))
                    }
                }), a(r, "pointercancel", h => {
                    u.delete(h.pointerId) && (clearTimeout(V), k = E = null), e()
                }), a(r, "wheel", h => {
                    if (h.ctrlKey) return;
                    const C = h.deltaMode === 1 ? 16 : h.deltaMode === 2 ? 800 : 1;
                    On(h.deltaX * C, h.deltaY * C, x(h))
                }, {
                    passive: !0
                });
                const X = () => (c.defaultView || window).scrollY || 0;
                let A = X(),
                    Z = -1e9;
                a(c, "scroll", h => {
                    const C = X(),
                        J = x(h),
                        le = C - A,
                        be = J - Z < 150;
                    A = C, Z = J, be && On(0, le, J)
                }, {
                    passive: !0
                }), a(r, "contextmenu", h => {
                    h.preventDefault()
                }), a(c.documentElement || c, "pointerleave", h => {
                    h.pointerType !== "touch" && e()
                });
                const W = c.defaultView || window;
                return a(W, "blur", () => {
                    u.clear(), k = E = null, clearTimeout(V), e()
                }), a(c, "visibilitychange", () => {
                    c.hidden && (u.clear(), k = E = null, clearTimeout(V), e())
                }), () => {
                    clearTimeout(V), b.forEach(h => h())
                }
            }
        }
        const yn = {
            create: Bn,
            Shake: Dt,
            TUNE: he
        };
        Ye.CatController = yn, typeof module < "u" && (module.exports = yn)
    }(typeof globalThis < "u" ? globalThis : window);
    const pn = Ye => document.getElementById(Ye),
        Hn = CatClips.clips,
        Gn = -Math.PI / 4,
        ho = .3746,
        Zn = matchMedia("(prefers-reduced-motion: reduce)"),
        po = matchMedia("(hover: none)"),
        $n = (Ye, _e, lt) => Math.min(lt, Math.max(_e, Ye));

    function so(Ye) {
        const _e = Math.min(devicePixelRatio || 1, 2),
            lt = Ye.clientWidth,
            l = Ye.clientHeight,
            ve = Math.round(lt * _e),
            S = Math.round(l * _e),
            q = Ye.getContext("2d");
        return (Ye.width !== ve || Ye.height !== S) && (Ye.width = ve, Ye.height = S), q.setTransform(_e, 0, 0, _e, 0, 0), q.clearRect(0, 0, lt, l), [q, lt, l]
    }

    function yo(Ye, _e) {
        const lt = Hn[Ye].pose(_e, Gn);
        return lt.root.yaw += Gn, lt
    }
    const Jn = [
        [
            ["pawLeft", 1],
            ["pawRight", 1]
        ],
        [
            ["pawBoth", 1]
        ],
        [
            ["roll", 3]
        ],
        [
            ["purr360", 1]
        ],
        [
            ["spinFall", 1]
        ],
        [
            ["stretch", 1]
        ],
        [
            ["meow", 1]
        ],
        [
            ["lieDown", 1],
            ["sleep", 1],
            ["wake", 1]
        ]
    ];
    let nn = {
            clip: "sit",
            t: 0,
            times: .3
        },
        Qn = [],
        _n = -1,
        eo = null,
        io = null,
        Tn = 1,
        to = 1,
        mn = null,
        jn = [0, 0, 0];

    function zo() {
        !Qn.length && nn.clip === "sit" && (_n = (_n + 1 + Math.floor(Math.random() * (Jn.length - (_n < 0 ? 0 : 1)))) % Jn.length, Qn = [...Jn[_n]]);
        const [Ye, _e] = Qn.shift() || ["sit", (1.5 + Math.random() * 2) / Hn.sit.duration];
        eo = io, Tn = 0, nn = {
            clip: Ye,
            t: 0,
            times: _e
        }
    }

    function no(Ye) {
        const [_e, lt, l] = so(pn("big")), ve = Math.min(l / 156, lt / 200, 5), S = lt / 2, q = l / 2 + 34 * ve, Ze = 1 - Math.exp(-Ye / .1);
        nn.t += Ye / Hn[nn.clip].duration, nn.t >= nn.times && zo();
        let ge = yo(nn.clip, Hn[nn.clip].loop ? nn.t % 1 : nn.t);
        Tn = Math.min(1, Tn + Ye / .2), eo && Tn < 1 && (ge = CatPose.lerp(eo, ge, Tn * Tn * (3 - 2 * Tn))), io = structuredClone(ge);
        const ee = pn("big").getBoundingClientRect(),
            H = mn ? [$n((mn[0] - ee.left - S) / 320, -1, 1), $n((mn[1] - ee.top - q + 62 * ve) / 260, -1, 1), 1] : [jn[0], jn[1], 0];
        jn = jn.map((ze, rt) => ze + (H[rt] - ze) * Ze), to += ((nn.clip === "sit") - to) * Ze;
        const [ye, Ne] = jn, we = jn[2] * to;
        ge.head.yaw += we * $n(ye * .95 - Gn * .75, -.35, 1.1), ge.head.pitch += we * Ne * .22, ge.eyes.lookX += we * ye * .8, ge.eyes.lookY -= we * Ne * .6, _e.fillStyle = "#e9b53a", _e.beginPath(), _e.ellipse(S, q, 88 * ve, 88 * ve * ho, 0, 0, 7), _e.fill(), CatRig.draw(_e, ge, {
            x: S,
            y: q,
            scale: ve,
            view: [0, 0, lt, l]
        })
    }
    let bn = null,
        ro = 0;
    const ao = Ye => {
        for (const _e of ["cursor", "dot"]) pn(_e).classList.toggle("shy", Ye)
    };

    function xo(Ye, _e) {
        bn = CatController.create({
            x: Ye,
            y: _e,
            scale: .95,
            reducedMotion: !1
        }), bn.setBounds(innerWidth, innerHeight), bn.attach(window), pn("cursor").hidden = pn("dot").hidden = !1, document.documentElement.classList.add("live")
    }

    function go(Ye, _e) {
        pn("cursor").style.opacity = document.querySelector("a:hover") ? 0 : "";
        const lt = bn.update(Ye, _e),
            [l] = so(pn("cursor")),
            ve = Math.round(lt.x) - 220,
            S = Math.round(lt.y) - 300;
        pn("cursor").style.transform = `translate3d(${ve}px,${S}px,0)`, CatRig.draw(l, lt.pose, {
            x: lt.x - ve,
            y: lt.y - S,
            scale: lt.scale
        })
    }
    addEventListener("pointermove", Ye => {
        Ye.pointerType !== "mouse" || po.matches || Zn.matches || (mn = [Ye.clientX, Ye.clientY], bn || xo(...mn), ao(!1), pn("dot").style.transform = `translate3d(${mn[0]}px,${mn[1]}px,0)`)
    }, {
        passive: !0
    }), document.documentElement.addEventListener("pointerleave", () => {
        mn = null, ao(!0)
    });

    function co(Ye) {
        const _e = Math.min(.05, (Ye - ro) / 1e3 || .016);
        ro = Ye, no(_e), bn && go(_e, Ye), requestAnimationFrame(co)
    }
    addEventListener("resize", () => {
        bn && bn.setBounds(innerWidth, innerHeight), Zn.matches && no(0)
    }), Zn.matches ? no(0) : requestAnimationFrame(co)
})();