# RFC 0229. Identify structured text across the existing cutoffs

BF11 lost to method 5 on UnicodeData.txt, the package log and MIME
XML. The log was too small for the medium model. The XML failed the
ASCII test. First force the existing MF12 and SF11 predictors on XML.
Use the previous forced log and Unicode runs as controls. If MF12
passes, test a selector for recurring structured records including
UTF-8 within 4 MiB. Require wins on all six RFC 0228 development
files against ZPAQ method 5 by complete file size. A larger table
alone does not justify a new method. Measure costs against BF11 too.
Try to spend less memory and decode time than forcing MF12 everywhere.

Keep previous routes on Calgary, standard Canterbury, the Large
Corpus and the two 2 MiB enwik9 windows as regression checks. Freeze
before testing GDCM Part3.xml, Unicode NamesList.txt and the system
Perl collation table. Enforce at most 1.25 times BF11 on transfer.
Use one worker, decimal GB address limit, exact cmp, one warm-up
and five measured rounds for the main comparisons. No filename hints.

## Decision

Proceed to [RFC 0230](0230-record-keys.md). Forced MF12 won on
MIME XML but needed over 210 MiB in each direction. SF11 missed by
267 bytes. Reject unconditional MF12 for the low-memory objective.
The selector needs a third option. RFC 0231 relaxes byte identity
on the two XML windows to a size guard because one contains records.
See the [screen costs](../../research/experiments/2026-12-17-records.md).
