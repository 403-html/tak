# RFC 0131. Code the local run alphabet over matched tensor and classical bases

RFC 0130 found a much larger predictive gain from the local alphabet than from a single successor. The smoothed update beat fast switching on Calgary. Keep that smoothed update for the local expert. Compare it above RLC1 and RLS1 to isolate the contribution of the underlying tensor posterior under identical inputs. No rank increase. The next rank depends on the relative local frequencies of multiple alternatives across the preceding 64 runs.

## Acceptance and accounting

Test both new profiles and both unmodified bases on all Calgary members, three 16 MiB RFC 0125 enwik9 windows, both RFC 0129 transfer panels and /usr/bin/paste, GIMP Paper/marble2.pgm and the GPL-2 text. Keep new panel results separate. Advance to full enwik9 if the tensor-backed local model beats its original base and the local classical control on pooled Calgary and windows, improves over its base on each transfer panel, restores exactly, and stays within the 1 GiB process limit. Record each complete artifact including headers. Measure one pass and both process peaks. Use one warm-up and five repetitions on the last transfer panel to check performance. The controls differ only in the RFC 0119 switching update. Both retain earlier components shared by RLC1 and RLS1.

## Research decoder

ALC1 uses RLC1 and ALS1 uses RLS1. Initialize an empty 64-run symbol ring, 256 zero counts and 256 weights of 32768 per block. Use the existing run rank grammar. Exclude the current move-to-front byte and skip local prediction for the first run or when no eligible mass exists. Give each other symbol its count in the ring. At each rank decision compute the eligible mass n under its current prefix and the zero-branch mass z. The rank magnitude at level j splits at rank 2^(j+1). A residual splits its remaining interval at the midpoint. The base zero frequency is p from the original profile.

Let Q=65536 and w be the current front byte's stored hot weight. Initialize cache responsibility v=floor(3w/4). If n and v are positive, set d=Qn and m=(Q−v)pn+4096vz. Code with zero frequency clamp(floor((m+d/2)/d),1,4095). On a zero bit use h=m and c=z. On a one bit use h=4096d−m and c=n−z. Replace v with min(Q−1,floor((Q·4096vc+h/2)/h)). A zero mass or zero responsibility codes the base frequency alone and sets v=0. Update the base with the same decoded bit. All divisions are integer floors, including half-denominators.

After the rank, the posterior for hot given the base component alone is b=floor(Qw/(4Q−3w)). Compute t=v+floor((Q−v)b/Q). Set the stored weight to floor((31w+128+floor(65280t/Q)+16)/32). Every run, including the first, appends the decoded symbol and evicts the oldest when full. Length bits follow the original base rules. The same decoded symbols update both models. No extra stream or parameter bytes.

## Conformance trace

Initialize MTF in byte order. At run i=0..511 choose symbol (floor(i/9)+11(i modulo 5)) modulo 37 and advance it modulo 37 if equal to the front. Use each symbol's original rank grammar and base zero frequency 1+((137i+503j) modulo 4095) at its j-th bit, starting j at zero. From hexadecimal cbf29ce484222325, XOR each emitted zero frequency into the digest and multiply by hexadecimal 100000001b3 modulo 2^64. An independent calculation that enumerates eligible symbols and filters their rank paths gives 3846 frequencies and digest 64f1179f8336a134.

## Frozen workload transfer

After the physical screen, freeze both encoders and run the four factorial cells on the Debian PROJ SQLite database, the ISO 3166-2 JSON file and the SNAP ca-CondMat collaboration graph. Report every result, including regressions. Use this panel to assess transfer to structured data. It does not tune or select a model.

## Decision

Retain ALC1 as the best verified enwik9 research profile at 184,331,563 bytes. Both local-alphabet profiles remain available for independent comparison. No stable stream ID is assigned.

[Complete artifacts and measurements](../../research/experiments/2026-12-05-local-alphabet.md)
