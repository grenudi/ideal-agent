# ide-use, 2026-12-08: what was counted

ideal-agent ide-use 0.3.98 over ~/.claude/projects, run 2026-12-08 about 16:00 CET. A line per session that worked on Rust: id, title, counts (src/ide_use.rs says what each counts).

## The four sessions the Top counted

```
35932b2b-9c25-46e3-9427-28d32717bb10 b-rlcl-lec--builder--rust-lowering-chains-lensed--lens-editor-core ide=0 rename=0 rust-edits=1 rust-shell-edits=25 in-place=16 rust-searches=18
2c391f74-df0b-43c4-9f93-2d5ff243d567 b-rlcl-rfs--builder--rust-lowering-chains-lensed--ra-fork-submodule ide=17 rename=0 rust-edits=0 rust-shell-edits=5 in-place=11 rust-searches=9
46d739c7-7552-424c-a661-44037c384e65 rl-or-lilc--research-lead--one-research--lens-into-lowering-chain ide=0 rename=0 rust-edits=6 rust-shell-edits=8 in-place=11 rust-searches=20
afa0035b-0cdf-4e2e-bd8b-02eb6a0c66d5 rl-or-alc--research-lead--one-research--altering-lowering-chain ide=0 rename=0 rust-edits=0 rust-shell-edits=24 in-place=10 rust-searches=10
```

## The last 7 days (--days 7 --check, exit 1)

```
a2573e1b-c4ad-4edc-bd41-5d3f99fcd421 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=5 rust-searches=2
19cacdb4-ddc3-4303-8205-cc3c07242f61 Launcher: lab-tools builder ide=0 rename=0 rust-edits=3 rust-shell-edits=11 in-place=9 rust-searches=22
3826b046-5f5b-48ca-9872-94ac9d1cb20d Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=27 rust-searches=1
54839f83-bc85-4e4d-836d-4c3df5270131 Launcher: lab-tools builder ide=0 rename=0 rust-edits=6 rust-shell-edits=4 in-place=4 rust-searches=5
705b1837-7086-4d09-a70d-587789dabeca Launcher: walleye builder ide=0 rename=0 rust-edits=8 rust-shell-edits=10 in-place=8 rust-searches=28
ed72609b-af84-4607-ae12-d6488516ca4a Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=27 in-place=30 rust-searches=13
401c1420-47ff-4e8d-bfbf-5d95fc3ed253 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=18 in-place=14 rust-searches=16
95b5349d-5df5-4fca-a8e2-cc5f41c5f513 Launcher: walleye builder ide=0 rename=0 rust-edits=6 rust-shell-edits=12 in-place=17 rust-searches=39
ca9b62be-4f58-4260-8acc-a0089695cab7 Launcher: lab-tools builder ide=0 rename=0 rust-edits=6 rust-shell-edits=4 in-place=3 rust-searches=15
9981eb19-a162-45cd-8b9e-7af7810442c3 Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=2
2fafaa41-6aaf-4f88-b9de-ced21e9d71ee Launcher: lab-tools builder ide=0 rename=0 rust-edits=1 rust-shell-edits=21 in-place=19 rust-searches=15
dcfcda17-27d1-407f-a7b9-01145d2762fe Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=1
97c01398-cbdc-48c0-aebe-3b7c66c706ac Launcher: lab-tools builder ide=0 rename=0 rust-edits=4 rust-shell-edits=11 in-place=14 rust-searches=8
6714496c-ec90-492f-9b82-7684ab83e599 Launcher: lab-tools builder ide=0 rename=0 rust-edits=1 rust-shell-edits=4 in-place=10 rust-searches=5
186f9692-1867-4df3-98b0-b1ade14caf5f Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=5 in-place=4 rust-searches=5
cef061bf-d03f-4e2e-981d-8614b0332929 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=2 in-place=6 rust-searches=4
bb308a19-f669-4768-a8b4-c6552e0787b1 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=16 in-place=17 rust-searches=20
501ea2d0-6170-449c-a5e4-7eb0015f8338 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=3 in-place=7 rust-searches=2
a54686c6-681c-4a2e-b972-e9b62c7f8b36 Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=1
f4d689c3-15f2-42d1-87ff-0585284e859b Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=1 rust-searches=8
99870de4-5212-462d-b9ee-9009ca66c559 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=15
6600e9f4-035d-4a31-af13-ef2ab10614c1 Launcher: walleye keeper ide=0 rename=0 rust-edits=10 rust-shell-edits=7 in-place=20 rust-searches=24
3d07bbf3-fc3c-4ee9-9eab-1aec53350d22 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=16 in-place=13 rust-searches=12
1de9e6aa-e25f-4ac8-a4a4-111c176e7332 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=6 in-place=25 rust-searches=11
fbc075b8-fd72-4b42-a081-f993cd3b2444 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=6 in-place=8 rust-searches=11
aca023f1-feb2-4a4d-8016-e5dd00427531 Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=3
a1f1dbc5-6267-408c-be41-f64ae433afb0 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=18 in-place=13 rust-searches=17
3817ffcb-1470-4884-bf1a-9976eb50b5d6 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=3 rust-searches=8
e72404b6-c3a8-4f43-a417-8bda230e893e Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=11 in-place=11 rust-searches=11
dcfbf419-7dfe-4225-8a8f-1a47844f2802 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=5
2927a669-fb67-4101-b171-18c4e92e2e2f Launcher: lab-tools builder ide=0 rename=0 rust-edits=1 rust-shell-edits=6 in-place=4 rust-searches=15
4fbe5996-8c80-48aa-acd1-65a2dcfde493 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=11 rust-searches=2
acaf7407-87a1-4808-b0b2-73fe95f62633 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=7 in-place=5 rust-searches=16
dda86565-1aa9-4a79-8d41-431a694bc604 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=6 rust-searches=6
509e47dd-c4c6-487a-92d3-615893bf84b8 Launcher: lab-tools builder ide=0 rename=0 rust-edits=1 rust-shell-edits=19 in-place=20 rust-searches=37
815b52f9-1766-4478-99dc-d4e9dd4e43b9 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=9 in-place=11 rust-searches=9
eab442e5-f00a-4c6d-9e16-667ff4180a1f Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=12 rust-searches=1
5ecfe581-fb31-4e49-9a1d-f10cbf77ff89 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=1 in-place=21 rust-searches=1
25ee518c-a241-4299-86a7-4be09809dd9b Launcher: lab-tools builder ide=0 rename=0 rust-edits=2 rust-shell-edits=9 in-place=21 rust-searches=10
d8d999c4-2352-4545-b957-405d53d74d63 Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=1
a95d8535-517a-4066-a944-88884beff158 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=3 in-place=8 rust-searches=5
ff2835e4-7f20-4bf0-87ca-b636ddf8dafc Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=3
ddefcc5a-bdb6-468a-b4cb-37b0c16c10fd Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=1 rust-searches=3
e71b4341-1c50-42a3-a965-3eabbce957e4 Launcher: lab-tools builder ide=0 rename=0 rust-edits=11 rust-shell-edits=4 in-place=3 rust-searches=22
3bbacd4e-0c42-4551-b1d4-970397c72f41 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=15 rust-searches=2
1c5969d1-6b38-4488-ab78-6557d90201c9 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=6 in-place=8 rust-searches=10
7007ce97-bee6-458e-ae80-a2551c170bda Top Coordinator ide=0 rename=0 rust-edits=7 rust-shell-edits=63 in-place=94 rust-searches=70
efabb834-08ce-4802-a682-c65a13d08a89 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=13 in-place=10 rust-searches=8
e41ea81e-5076-4dfe-8bce-b94612d19ec4 Launcher: walleye builder ide=0 rename=0 rust-edits=1 rust-shell-edits=41 in-place=35 rust-searches=41
f3467f90-df55-4b79-b42c-b674b504293a Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=10
b79a48df-d17c-4bd2-a8ce-04a9ecaf9e2a Research: osfact design review for the author ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=4
2c8adae1-6662-492e-9b19-d5dc938b1a29 Research: osfact design note for the author ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=21 rust-searches=8
4476a4b6-dd8b-4f19-aef5-908575e94c0c Research: package install scripts in osfact roots ide=0 rename=0 rust-edits=0 rust-shell-edits=1 in-place=0 rust-searches=3
d54d904a-e519-48c1-b403-6e93d5599b75 Research: bring-up on the composed base ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=2 rust-searches=2
b7175e68-ff95-4fd6-a9bc-73c28dbdbb8c Research: a readable console on any device ide=0 rename=0 rust-edits=2 rust-shell-edits=1 in-place=1 rust-searches=4
c64d122f-9470-489b-bccd-f1147832ff46 Research: Debian as walleye's base ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=3 rust-searches=7
199b41d2-73ed-445e-8fd6-9337b35b4bde Research: why agents route around what we have ide=0 rename=0 rust-edits=4 rust-shell-edits=4 in-place=14 rust-searches=5
93ca9600-1b8b-46a5-af33-e0121cba6745 Research: typed relations between systems ide=0 rename=0 rust-edits=1 rust-shell-edits=1 in-place=1 rust-searches=6
0a60818d-317b-4a7a-a84c-53bc159084e6 Research: one Rust IDE for agents and the author ide=0 rename=0 rust-edits=2 rust-shell-edits=2 in-place=5 rust-searches=10
0f9a6a3e-77b2-4303-be6d-6527126c0aba tad-engine: find the base from tad.toml ide=0 rename=0 rust-edits=10 rust-shell-edits=5 in-place=8 rust-searches=14
0cbf1e38-cc60-448e-a0b8-72821219bb64 Design: rust-ide-one ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=15 rust-searches=15
d22d45be-1716-4c09-89b7-aeb2d27bd351 Steward: structure review of linux-phone-oco ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=27 rust-searches=1
c207299a-2038-4899-ac9f-5490b01aed93 Launcher: lab-tools builder ide=0 rename=0 rust-edits=2 rust-shell-edits=7 in-place=8 rust-searches=36
87166177-ed11-42df-b905-79cd0f4f2aab Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=6 rust-searches=3
91b8da34-59f0-45e3-b4c8-81ec4f17f8cc Launcher: lab-tools builder ide=0 rename=0 rust-edits=7 rust-shell-edits=19 in-place=23 rust-searches=20
3c0b6f57-fcb5-486d-bfe2-69dda2423493 Launcher: lab-tools builder ide=0 rename=0 rust-edits=9 rust-shell-edits=13 in-place=15 rust-searches=19
ab55a1cf-0e8f-4d13-95d8-81fb4144d709 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=3 rust-searches=2
22d774df-2a58-4ffb-af36-02dd3b607eb6 Launcher: walleye builder ide=0 rename=0 rust-edits=1 rust-shell-edits=23 in-place=23 rust-searches=8
d7ad1554-fcc6-4815-9940-78dbc8f7e826 Launcher: walleye builder ide=0 rename=0 rust-edits=2 rust-shell-edits=7 in-place=10 rust-searches=25
326608d8-135b-4ada-ab62-a5f423b4dfda Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=4 rust-searches=2
e36649de-242c-411f-8228-a7a1e4f372c7 Launcher: lab-tools builder ide=0 rename=0 rust-edits=19 rust-shell-edits=33 in-place=35 rust-searches=38
8be01857-7c7b-4382-80ee-90c059a5ed28 Research: what makes rust-ide-one a proper IDE ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=14 rust-searches=2
44e5dd2d-f786-460b-bdfa-b72d2d8802c7 Launcher: lab-tools builder ide=0 rename=0 rust-edits=2 rust-shell-edits=9 in-place=6 rust-searches=26
703c9dcb-e81c-4c94-9fa7-dcd8ba4ca8bd git-rhizoid-builder: follow lays a base in a folder ide=0 rename=0 rust-edits=6 rust-shell-edits=2 in-place=5 rust-searches=6
57be8894-b53a-4598-980d-ecf8da7c50d5 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=2
8c244538-748a-49ba-8383-feaab5a30318 Launcher: walleye builder ide=0 rename=0 rust-edits=16 rust-shell-edits=9 in-place=3 rust-searches=25
cc8f8816-4717-499f-bc80-08a109e9dd59 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=12 in-place=9 rust-searches=17
c53a5438-9fe5-44af-87bf-4dca02c8c688 Launcher: walleye builder ide=0 rename=0 rust-edits=1 rust-shell-edits=3 in-place=40 rust-searches=28
a89c0071-fa95-430e-8510-cf7cf77004c5 Launcher: lab-tools builder ide=0 rename=0 rust-edits=17 rust-shell-edits=3 in-place=6 rust-searches=26
b733630d-cae8-4ad8-87fe-9320f9898631 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=4 rust-searches=3
5afd7a5a-5285-478b-bb75-daa21f043b42 Launcher: lab-tools builder ide=0 rename=0 rust-edits=10 rust-shell-edits=14 in-place=11 rust-searches=27
25334d0b-39d5-4fb4-9a68-0aefd1db27ec Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=16 in-place=13 rust-searches=18
f6fe435a-753e-4f83-92f9-3885b781f294 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=1 in-place=13 rust-searches=6
041ebc50-2013-482a-8450-0e8c787b7754 Launcher: lab-tools builder ide=0 rename=0 rust-edits=7 rust-shell-edits=9 in-place=9 rust-searches=29
64744392-1080-4ed9-b38c-6bc416df7e71 Launcher: lab-tools builder ide=0 rename=0 rust-edits=1 rust-shell-edits=5 in-place=9 rust-searches=3
06b91177-8b5e-4b16-9d16-4ba5bae453f9 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=11 rust-searches=1
f85b2d8d-a3ba-49b8-89bd-2a90479c7462 Research: the kernel toolset for agents and the IDE ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=7 rust-searches=4
c13e10c4-4269-462c-b7c7-465b0840df57 Launcher: walleye builder ide=0 rename=0 rust-edits=3 rust-shell-edits=31 in-place=41 rust-searches=26
979b4038-ffa6-462e-a97e-e07a84e2bae0 Launcher: lab-tools builder ide=0 rename=0 rust-edits=5 rust-shell-edits=1 in-place=0 rust-searches=19
08351940-d8b6-4545-b315-cfbe3e2873a0 Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=1
f956838d-9295-4282-8cef-187f8d0b8f8e Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=31 in-place=24 rust-searches=8
8f1f3372-67d0-4a1a-99a8-9e9a3bc18d4e Launcher: lab-tools builder ide=0 rename=0 rust-edits=20 rust-shell-edits=13 in-place=6 rust-searches=40
6503e60f-ebd8-4e4b-9dc1-cc382030763e Launcher: walleye builder ide=0 rename=0 rust-edits=6 rust-shell-edits=8 in-place=29 rust-searches=24
896bd1b8-a09b-4e2b-bb08-908fd9e259cc Launcher: lab-tools builder ide=0 rename=0 rust-edits=11 rust-shell-edits=19 in-place=18 rust-searches=40
d108a3e0-1e73-40c5-a2c9-3f505f357e6c Launcher: walleye keeper ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=1
d74fe2ef-a980-4268-a96d-b6c4a482161f Launcher: walleye builder ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=4 rust-searches=12
a2cb40a5-04e0-4d70-a658-cb53823dd91c Drift round ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=2
cf874f41-0431-495d-b6af-06b30942be13 Launcher: lab-tools builder ide=0 rename=0 rust-edits=1 rust-shell-edits=20 in-place=16 rust-searches=31
b618ac79-69b0-44db-a891-4ee5c554eb47 Launcher: lab-tools builder ide=0 rename=0 rust-edits=0 rust-shell-edits=2 in-place=3 rust-searches=5
a9e9db28-a6da-4f73-906b-9e9aec76b675 Builder: conveyor init-repo ide=0 rename=0 rust-edits=23 rust-shell-edits=24 in-place=30 rust-searches=34
46e78291-e028-41cf-ac80-ea51def49a17 Research: rust-ide-one as an Arch package ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=2 rust-searches=1
db7b244f-d4f9-4c19-b59d-802af7aa56e9 Builder: conveyor's shared Arch repository ide=0 rename=0 rust-edits=19 rust-shell-edits=13 in-place=28 rust-searches=12
f64def21-ed1d-477e-bad7-52234e2d8c68 Research: the OS description as data ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=16 rust-searches=6
46d72606-e5c6-4dae-9748-587ffd005314 Research: every actor its own container ide=0 rename=0 rust-edits=0 rust-shell-edits=1 in-place=7 rust-searches=0
d470ca12-7ff6-46cc-b395-76338eb8dcff Builder: conveyor's Arch release gaps ide=0 rename=0 rust-edits=9 rust-shell-edits=23 in-place=68 rust-searches=29
be92e1f7-3592-4455-a43e-d0c418c73035 rlaps--research-lead--a-programs-surface ide=0 rename=0 rust-edits=0 rust-shell-edits=2 in-place=41 rust-searches=0
12a78327-dc27-4af7-99ab-5a6a80529f10 RTO - Research toward one ide=0 rename=0 rust-edits=11 rust-shell-edits=82 in-place=99 rust-searches=23
b51f75ca-935e-4ac3-ad5a-64d0f8ed7db8 Design: agents as threads in one Zed ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=5 rust-searches=2
a682c210-d547-45d9-b882-0165f19a3bdb OLPOCO - Orchestration of linux-phone-oco (renewed) ide=0 rename=0 rust-edits=8 rust-shell-edits=118 in-place=609 rust-searches=98
94358322-d0a9-4b0d-9fe7-53ad5159298d walleye coordinator: the Pixel 2 lane (renewed) ide=0 rename=0 rust-edits=0 rust-shell-edits=1 in-place=11 rust-searches=22
484e22c8-bec5-4d06-8743-ff17f62ad374 upstreams coordinator: the forks lane ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=32 rust-searches=2
d2219fca-0cdf-4b36-953e-f8d12c251720 IAR - ideal-agent: roles ide=0 rename=0 rust-edits=18 rust-shell-edits=150 in-place=614 rust-searches=149
54f8a76f-7818-4a5e-ab89-c438a6cc50c1 briopp--builder-rust-ide-one-pacman-packages ide=0 rename=0 rust-edits=20 rust-shell-edits=64 in-place=115 rust-searches=66
bd120e4a-65e7-40de-9a4f-2710ef95f553 s-ia-onpp--steward--ideal-agent--one-name-per-purpose ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=24 rust-searches=9
2febab64-024d-4063-85cd-0ce88947d51f rl-or-apc--research-lead--one-research--a-program-composition ide=0 rename=0 rust-edits=3 rust-shell-edits=6 in-place=42 rust-searches=0
b999ec10-807e-46ee-8c3b-61fee2eb5983 rl-or-alfo--research-lead--one-research--a-lisp-for-one ide=0 rename=0 rust-edits=0 rust-shell-edits=2 in-place=27 rust-searches=0
9bb4b2b1-4ec0-4d0c-bfec-f5a3d1b8e3f0 rl-or-tinoo--research-lead--one-research--there-is-no-one-offs ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=4 rust-searches=0
aa4de974-bdb8-43f2-801f-ecaa467d2bfa rl-or-ik--research-lead--one-research--idea-koyaanisqatsi ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=35 rust-searches=0
a256c5dd-f234-466c-94aa-32951a5c61a7 rl-or-tton--research-lead--one-research--the-tree-of-needs ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=7 rust-searches=0
99be3ac2-1249-495d-90e7-93716217b69d rl-or-ebm--research-lead--one-research--event-based-model ide=0 rename=0 rust-edits=1 rust-shell-edits=0 in-place=24 rust-searches=0
188eebad-20cf-43e9-9001-171c24666704 rl-or-elal--research-lead--one-research--event-lisps-and-layers ide=0 rename=0 rust-edits=0 rust-shell-edits=3 in-place=22 rust-searches=1
44a5dcad-7de3-4b3f-a0aa-41cdffe9fe4e rl-or-har--research-lead--one-research--hardware-aware-rust ide=0 rename=0 rust-edits=1 rust-shell-edits=3 in-place=13 rust-searches=0
091840f2-7301-4b4f-94ba-f87acab4d52d b-te-rok--builder--tad-engine--render-off-by-key ide=0 rename=0 rust-edits=7 rust-shell-edits=12 in-place=14 rust-searches=16
2fe271f1-8079-4c52-988c-3c715c0a2246 b-ikb-o--builder--ideal-knowledge-base--owner ide=0 rename=0 rust-edits=3 rust-shell-edits=86 in-place=362 rust-searches=65
afa0035b-0cdf-4e2e-bd8b-02eb6a0c66d5 rl-or-alc--research-lead--one-research--altering-lowering-chain ide=0 rename=0 rust-edits=0 rust-shell-edits=24 in-place=10 rust-searches=10
46d739c7-7552-424c-a661-44037c384e65 rl-or-lilc--research-lead--one-research--lens-into-lowering-chain ide=0 rename=0 rust-edits=6 rust-shell-edits=8 in-place=11 rust-searches=20
35932b2b-9c25-46e3-9427-28d32717bb10 b-rlcl-lec--builder--rust-lowering-chains-lensed--lens-editor-core ide=0 rename=0 rust-edits=1 rust-shell-edits=25 in-place=16 rust-searches=18
2c391f74-df0b-43c4-9f93-2d5ff243d567 b-rlcl-rfs--builder--rust-lowering-chains-lensed--ra-fork-submodule ide=17 rename=0 rust-edits=0 rust-shell-edits=5 in-place=11 rust-searches=9
10ae7dc4-3768-4430-9bdc-87561fe94dbb b-rio-o--builder--rust-ide-one--owner ide=0 rename=0 rust-edits=25 rust-shell-edits=333 in-place=287 rust-searches=201
11425692-4cb0-4ea9-8b77-12e8a671844d git-rhizoid-builder: dated release tags and worktree builds ide=0 rename=0 rust-edits=14 rust-shell-edits=16 in-place=40 rust-searches=41
77030be0-8a7a-4b2a-9040-d92ad34e6591 lc-gr-o--lane-coordinator--git-rhizoid--owner ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=5 rust-searches=12
91fa02a1-77de-4cca-8228-452e4669c188 c-t-o--coordinator--top--owner ide=3 rename=2 rust-edits=0 rust-shell-edits=0 in-place=33 rust-searches=6
2776a72a-823b-4bc0-9846-176000d13895 b-rlcl-rfs: finish rust-analyzer cutting build ide=0 rename=0 rust-edits=0 rust-shell-edits=0 in-place=0 rust-searches=5
36b4564d-0500-4653-b3f2-ff2d33b4d84a b-ia-auti--builder--ideal-agent--agents-use-the-ide ide=3 rename=0 rust-edits=21 rust-shell-edits=3 in-place=1 rust-searches=16
ide-use: 473 sessions read, 134 worked on Rust: 3 through the IDE, 86 changed Rust by shell
ide-use: 86 session(s) changed Rust by shell: Rust is changed with the file tools and renamed through rename_symbol (decision 2026-12-08-rust-through-the-ide)
```
