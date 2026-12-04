# Sources

Read this when you need the origin of a rule, a smell or a weight, or when re-checking the skill
against new editions (SKILL.md §8). Web sources were accessed on 2026-12-03 unless an entry
says otherwise; entries marked "not opened" or "verified via listings" were identified but not
read in full, so prefer the matching `C-` entry where one exists. Some sources appear under more
than one key (for example RFC 9110 as `S-RFC9110` and `C-1`), because three research passes kept
their own lists; merging them is a maintenance task. Keys are cited in the references as `[KEY]`.

Key families:
- `B-` books, `P-` papers and research artefacts, `S-` standards and normative guidelines,
  `T-` tools and scoring models (section 1, from the smells-and-scoring research);
- `C-` standards, specifications and tools with their status checked on 2026-12-03 (section 2);
- `O-` API providers' own guidelines, policies and engineering posts (section 3).

Evidence grades used in the smell catalogue and the scoring model: **E1** controlled experiment or
large-sample measurement; **E2** expert consensus, interview or survey study, or a normative
standard; **E3** pattern-community review or a single practitioner source; **J** our judgement.

Status notes that matter (2026-12-03): Problem Details is RFC 9457 (obsoletes 7807); the QUERY
method is RFC 10008 (June 2026); the Deprecation header is RFC 9745 (March 2025); Sunset is
RFC 8594 (Informational); RateLimit header fields (draft -12) and Idempotency-Key (draft -09)
are still Internet-Drafts; OAuth 2.1 is draft -17; the RFC 8725 update is in the RFC Editor
queue; OpenAPI 3.2.1 is current; GraphQL's latest edition is September 2026; Rate My OpenAPI has
shut down and Optic is archived.

## Contents
1. Books, papers, standards and scoring models
2. Standards, specifications and tools (status checked)
3. API providers: guidelines, versioning and lifecycle policies

## 1. Books, papers, standards and scoring models
All URLs accessed 2026-12-03. "(verified)" = opened during this research; "(not opened)" =
cited from knowledge or search listing only and should be checked before quoting.

### 1.1 Books

- [B-LAURET2] Lauret, A. *The Design of Web APIs*, 2nd ed. Manning, 2025. ISBN 9781633438149.
  https://manning.com/books/the-design-of-web-apis-second-edition (verified via listings)
- [B-GEEWAX] Geewax, J.J. *API Design Patterns*. Manning, 2021. ISBN 9781617295850.
  https://www.manning.com/books/api-design-patterns (verified via listings)
- [B-HIGG] Higginbotham, J. *Principles of Web API Design: Delivering Value with APIs and
  Microservices*. Addison-Wesley, 2021 (© 2022). ISBN 9780137355631.
  https://www.informit.com/store/principles-of-web-api-design-delivering-value-with-9780137355631
- [B-PAD] Zimmermann, O., Stocker, M., Lübke, D., Zdun, U., Pautasso, C. *Patterns for API
  Design: Simplifying Integration with Loosely Coupled Message Exchanges*. Addison-Wesley, 2022
  (© 2023). ISBN 9780137670109.
  https://www.pearson.com/store/p/api-design-patterns-simplify-your-remote-service-interface/P200000002117/9780137670109
- [B-CAM] Medjaoui, M., Wilde, E., Mitra, R., Amundsen, M. *Continuous API Management*, 2nd
  ed. O'Reilly, 2021. ISBN 9781098103514 (O'Reilly) / 9781098103521 (print).
  https://www.oreilly.com/library/view/-/9781098103514/
- [B-MASSE] Massé, M. *REST API Design Rulebook*. O'Reilly, 2011. ISBN 9781449310509
  (not opened; rule list verified indirectly through [P-KOTSTEIN21]).
- [B-RWA] Richardson, L., Amundsen, M. (foreword S. Ruby). *RESTful Web APIs*. O'Reilly,
  2013. ISBN 9781449358068. https://www.oreilly.com/library/view/-/9781449359713/ ;
  https://www.crummy.com/writing/RESTful-Web-APIs
- [B-AMUND-COOK] Amundsen, M. *RESTful Web API Patterns and Practices Cookbook*. O'Reilly,
  2022. https://www.oreilly.com/library/view/-/9781098106737
- [B-MAA] Gough, J., Bryant, D., Auburn, M. *Mastering API Architecture*. O'Reilly, 2022.
  ISBN 9781492090632. https://www.oreilly.com/library/view/mastering-api-architecture/9781492090625/
- [B-MADDEN] Madden, N. *API Security in Action*. Manning, 2020. ISBN 9781617296024
  (not opened).
- [B-JIN] Jin, B., Sahni, S., Shevat, A. *Designing Web APIs*. O'Reilly, 2018.
  ISBN 9781492026921 (not opened).
- [B-STURGEON] Sturgeon, P. *Build APIs You Won't Hate*. Leanpub, 2015; 2nd ed. in progress.
  https://leanpub.com/build-apis-you-wont-hate ; https://leanpub.com/build-apis-you-wont-hate-2/
- [B-APIGEE] Apigee. *Web API Design: The Missing Link*. 2016, CC BY-SA.
  https://cloud.google.com/files/apigee/apigee-web-api-design-the-missing-link-ebook.pdf ;
  predecessor (Mulloy 2012): https://www.infoq.com/news/2012/03/web-api-design-book
- [B-FIELDING] Fielding, R.T. *Architectural Styles and the Design of Network-based Software
  Architectures*, ch. 5. PhD dissertation, University of California, Irvine, 2000.
  https://ics.uci.edu/~fielding/pubs/dissertation/rest_arch_style.htm (not opened)
- [B-FIELDING08] Fielding, R.T. "REST APIs must be hypertext-driven", 2008.
  https://roy.gbiv.com/untangled/2008/rest-apis-must-be-hypertext-driven (not opened; position
  also reported in [S-FOWLER-RMM] search excerpts)
- [B-DYNOWSKI] Dynowski, L., Dulak, M. *Learning API Styles*. O'Reilly, 2025.
  https://www.oreilly.com/library/view/learning-api-styles/9781098153984/
- [B-JARZYNA] Jarzyna, A., Amzani, S. *RESTful API Design Patterns and Best Practices*.
  Packt, 2025. https://www.oreilly.com/library/view/restful-api-design/9781835885284
- [B-SPICHALE] Spichale, K. *API-Design* (German). dpunkt, 2025.
  https://www.oreilly.com/library/view/api-design/9783988890344/

### 1.2 Academic papers and research artefacts

- [P-KOTSTEIN21] Kotstein, S., Bogner, J. "Which RESTful API Design Rules Are Important and How
  Do They Improve Software Quality? A Delphi Study with Industry Experts." SummerSOC 2021,
  CCIS, Springer. DOI 10.1007/978-3-030-87568-8_10. https://arxiv.org/abs/2108.00033
  (verified, full text)
- [P-BOGNER23] Bogner, J., Kotstein, S., Pfaff, T. "Do RESTful API design rules have an impact
  on the understandability of Web APIs?" *Empirical Software Engineering* 28(6):132, 2023.
  DOI 10.1007/s10664-023-10367-y. https://arxiv.org/html/2305.07346v3 (verified)
- [P-RESTRULER] Bogner, J., Kotstein, S., Abajirov, D., Ernst, T., Merkel, M. "RESTRuler:
  Towards Automatically Identifying Violations of RESTful Design Rules in Web APIs." arXiv
  2402.13710, 2024 (venue not verified). https://arxiv.org/html/2402.13710v1 (verified)
- [P-DIMEGLIO25] Di Meglio, S., Pontillo, V., Starace, L.L.L. "REST in Pieces: RESTful Design
  Rule Violations in Student-Built Web Apps." SEAA 2025 (accepted). https://arxiv.org/abs/2507.11689
  (verified abstract)
- [P-PELDSZUS26] Peldszus, S., Rutenkolk, J., Heide, M., Sollmann, J., Klatt, B., Köhne, F.,
  Berger, T. "Developer Perspectives on REST API Usability: A Study of REST API Guidelines."
  arXiv 2601.16705, 2026. https://arxiv.org/abs/2601.16705 (verified abstract)
- [P-PALMA14] Palma, F., Dubois, J., Moha, N., Guéhéneuc, Y.-G. "Detection of REST Patterns
  and Antipatterns: A Heuristics-Based Approach." ICSOC 2014, LNCS 8831, pp. 230-244.
  DOI 10.1007/978-3-662-45391-9_16.
- [P-PALMA15] Palma, F., Gonzalez-Huerta, J., Moha, N., Guéhéneuc, Y.-G., Tremblay, G. "Are
  RESTful APIs Well-Designed? Detection of Their Linguistic (Anti)Patterns." ICSOC 2015, LNCS
  9435, pp. 171-187. DOI 10.1007/978-3-662-48616-0_11.
- [P-PALMA17] Palma, F., Gonzalez-Huerta, J., Founi, M., Moha, N., Tremblay, G.,
  Guéhéneuc, Y.-G. "Semantic Analysis of RESTful APIs for the Detection of Linguistic Patterns
  and Antipatterns." *International Journal of Cooperative Information Systems* 26(2), 2017.
  DOI 10.1142/S0218843017420011.
- [P-PALMA-THESIS] Palma, F. Doctoral thesis, Polytechnique Montréal, 2015 (definitions of
  SODA-R and linguistic (anti)patterns). https://publications.polymtl.ca/1915/1/2015_FrancisPalma.pdf
  (verified, text extracted)
- [P-DEY24] Dey, K., Cao, H., Palma, F. "Assessing the Linguistic Design Quality of APIs of
  Distributed Systems and Microservices." CASCON 2024.
  https://www.cs.unb.ca/~hcao3/publications/2024-cascon/CASCON_Krishno.pdf (verified abstract)
- [P-PETRILLO16] Petrillo, F., Merle, P., Moha, N., Guéhéneuc, Y.-G. "Are REST APIs for Cloud
  Computing Well-Designed? An Exploratory Study." ICSOC 2016, LNCS 9936, pp. 157-170.
  DOI 10.1007/978-3-319-46295-0_10. https://hal.archives-ouvertes.fr/hal-01352738
- [P-RODRIGUEZ16] Rodríguez, C., Baez, M., Daniel, F., Casati, F., Trabucco, J.C., Canali,
  L., Percannella, G. "REST APIs: A Large-Scale Analysis of Compliance with Principles and
  Best Practices." ICWE 2016, LNCS, pp. 21-39. DOI 10.1007/978-3-319-38791-8_2.
  https://core.ac.uk/download/80335676.pdf (not opened)
- [P-TRAN21] Tran, V.T., Abdellatif, M., Guéhéneuc, Y.-G. "Formalising Solutions to REST API
  Practices as Design (Anti)patterns." ICSOC 2021. Slides:
  https://www.slideshare.net/slideshow/icsoc21/254191545 (verified slides)
- [P-LI13] Li, J., Xiong, Y., Liu, X., Zhang, L. "How Does Web Service API Evolution Affect
  Clients?" ICWS 2013. https://ieeexplore.ieee.org/abstract/document/6649592 (abstract only)
- [P-WANG14] Wang, S., Keivanloo, I., Zou, Y. "How Do Developers React to RESTful API
  Evolution?" ICSOC 2014, LNCS 8831, pp. 245-259. DOI 10.1007/978-3-662-45391-9_17.
  https://seal-queensu.github.io/publications/pdf/ICSOC-Shaohua-2014.pdf
- [P-ESPINHA14] Espinha, T., Zaidman, A., Gross, H.-G. "Web API Growing Pains: Stories from
  Client Developers and Their Code." CSMR-WCRE 2014, pp. 84-93. DOI
  10.1109/CSMR-WCRE.2014.6747228. Journal version: "Web API growing pains: Loosely coupled yet
  strongly tied." *Journal of Systems and Software* 100:27-43, 2015.
  https://azaidman.github.io/publications/espinhaCSMRWCRE2014.pdf
- [P-SOHAN15] Sohan, S.M., Anslow, C., Maurer, F. "A Case Study of Web API Evolution." IEEE
  SERVICES 2015, pp. 245-252. DOI 10.1109/SERVICES.2015.43.
- [P-LERCHER24] Lercher, A., Glock, J., Macho, C., Pinzger, M. "Microservice API Evolution in
  Practice: A Study on Strategies and Challenges." *Journal of Systems and Software*
  215:112110, 2024. DOI 10.1016/j.jss.2024.112110. https://arxiv.org/abs/2311.08175
- [P-SERBOUT-VERS] Serbout, S., Pautasso, C. "An Empirical Study of Web API Versioning
  Practices." ICWE 2023. https://oas-search.inf.usi.ch/pdf/icwe2023-serbout.pdf
- [P-SERBOUT-SEMVER] Serbout, S., Pautasso, C. "How Many Web APIs Evolve Following Semantic
  Versioning?" 2024 (Springer; venue per USI page). https://design.inf.usi.ch/node/405
- [P-SERBOUT-PHD] Serbout, S. PhD thesis, Università della Svizzera italiana, 2025.
  https://design.inf.usi.ch/sites/default/files/biblio/Souhaila_Serbout_PhD_Thesis.pdf
  (figure from search excerpt; not opened in full)
- [P-DILAURO22] Di Lauro, F., Serbout, S., Pautasso, C. Deprecation and operation-removal
  study of OpenAPI collections, ECSA 2022. https://oas-search.inf.usi.ch/pdf/ecsa-2022.pdf
  (figure from search excerpt; title not verified)
- [P-MYERS16] Myers, B.A., Stylos, J. "Improving API Usability." *Communications of the ACM*
  59(6):62-69, 2016. DOI 10.1145/2896587.
- [P-BRITO20] Brito, G., Valente, M.T. "REST vs GraphQL: A Controlled Experiment." ICSA 2020
  (venue per authors; not verified). https://arxiv.org/abs/2003.04761
- [P-WITTERN19] Wittern, E., Cha, A., Davis, J.C., Baudart, G., Mandel, L. "An Empirical
  Study of GraphQL Schemas." ICSOC 2019, LNCS 11895. DOI 10.1007/978-3-030-33702-5_1.
  https://arxiv.org/abs/1907.13012
- [P-IRC] Stocker, M., Zimmermann, O., et al. *Interface Refactoring Catalog*.
  https://interface-refactoring.github.io/ (verified)
- [P-IRC-SMELLS] Interface Refactoring Catalog, "Refactorings by Smells".
  https://interface-refactoring.github.io/refactorings/by-smells-drivers/ (verified)
- [P-IRC-EUROPLOP24] "Pattern-oriented API Refactoring: Addressing Design Smells and
  Stakeholder Concerns." EuroPLoP 2024.
  https://interface-refactoring.github.io/assets/PatternOrientedAPIRefactoringEuroPLoP2024.pdf
- [P-IRC-BLOG] Zimmermann, O. "How to Improve API Quality? A Catalog of Remote Interface
  Refactorings." 2026-06-27. https://ozimmer.ch/patterns/2026/06/27/InterfaceRefactoringCatalog.html
  (verified)
- [P-RBCTEST] "RBCTest: Leveraging LLMs to Mine and Verify Oracles of API Response Bodies"
  (title abbreviated per arXiv listing). arXiv 2504.17287, 2025. https://arxiv.org/html/2504.17287v3
  (figure from search excerpt)
- [P-NYSUS] NysusAI: LLM-based OpenAPI guideline checking. Master's thesis, University of
  Porto (date shown 2026). https://repositorio-aberto.up.pt/bitstream/10216/175499/2/786358.pdf
  (figures from search excerpt; not peer reviewed)

### 1.3 Standards and normative guidelines

- [S-RFC9110] Fielding, R., Nottingham, M., Reschke, J. RFC 9110 *HTTP Semantics*, 2022.
  https://www.rfc-editor.org/rfc/rfc9110
- [S-RFC9111] RFC 9111 *HTTP Caching*, 2022. https://www.rfc-editor.org/rfc/rfc9111
- [S-RFC9457] RFC 9457 *Problem Details for HTTP APIs*, 2023 (obsoletes RFC 7807).
  https://www.rfc-editor.org/rfc/rfc9457
- [S-RFC10008] RFC 10008 *The HTTP QUERY Method*, Proposed Standard, June 2026.
  https://datatracker.ietf.org/doc/draft-ietf-httpbis-safe-method-w-body/ (verified status)
- [S-RFC9745] Dalal, S., Wilde, E. RFC 9745 *The Deprecation HTTP Response Header Field*,
  March 2025. https://www.rfc-editor.org/rfc/rfc9745 (verified via datatracker listing)
- [S-RFC8594] RFC 8594 *The Sunset HTTP Header Field*, 2019. https://www.rfc-editor.org/rfc/rfc8594
- [S-RFC9700] Lodderstedt, T., Bradley, J., Labunets, A., Fett, D. RFC 9700 (BCP 240) *Best
  Current Practice for OAuth 2.0 Security*, January 2025. https://www.rfc-editor.org/info/rfc9700
- [S-RFC6750] RFC 6750 *OAuth 2.0 Bearer Token Usage*, 2012. https://www.rfc-editor.org/rfc/rfc6750
- [S-RFC6585] RFC 6585 *Additional HTTP Status Codes* (429), 2012. https://www.rfc-editor.org/rfc/rfc6585
- [S-RFC5789] RFC 5789 *PATCH Method for HTTP*, 2010. https://www.rfc-editor.org/rfc/rfc5789
- [S-RFC7396] RFC 7396 *JSON Merge Patch*, 2014. https://www.rfc-editor.org/rfc/rfc7396
- [S-RFC3339] RFC 3339 *Date and Time on the Internet: Timestamps*, 2002. https://www.rfc-editor.org/rfc/rfc3339
- [S-RFC7493] RFC 7493 *The I-JSON Message Format*, 2015. https://www.rfc-editor.org/rfc/rfc7493
- [S-RFC8259] RFC 8259 *The JSON Data Interchange Format*, 2017. https://www.rfc-editor.org/rfc/rfc8259
- [S-RFC4648] RFC 4648 *Base16, Base32, and Base64 Data Encodings*, 2006. https://www.rfc-editor.org/rfc/rfc4648
- [S-IDEMP] IETF draft-ietf-httpapi-idempotency-key-header-09, 21 Nov 2026 (Internet-Draft, not
  an RFC). https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/ (verified)
- [S-RATELIMIT] IETF draft-ietf-httpapi-ratelimit-headers-12, 20 Nov 2026 (Internet-Draft).
  https://datatracker.ietf.org/doc/draft-ietf-httpapi-ratelimit-headers/ (verified)
- [S-OWASP23] OWASP API Security Top 10, 2023 edition.
  https://owasp.org/API-Security/editions/2023/en/0x11-t10/ ; https://owasp.org/www-project-api-security/
- [S-OAS32] OpenAPI Specification 3.2.0 (announced September 2025). Upgrade guide:
  https://learn.openapis.org/upgrading/v3.1-to-v3.2.html
- [S-ASYNCAPI] AsyncAPI Specification. https://www.asyncapi.com/docs/reference/specification/latest (not opened)
- [S-CLOUDEVENTS] CNCF CloudEvents specification. https://github.com/cloudevents/spec (not opened)
- [S-STDWEBHOOKS] Standard Webhooks. https://www.standardwebhooks.com/ (verified)
- [S-FETCH] WHATWG Fetch Standard, CORS protocol and credentials.
  https://fetch.spec.whatwg.org/#cors-protocol-and-credentials (not opened)
- [S-GQL-HTTP] GraphQL over HTTP (draft). https://graphql.github.io/graphql-over-http/draft/ (not opened)
- [S-EIP-IDEMP] Hohpe, G., Woolf, B. "Idempotent Receiver", *Enterprise Integration Patterns*
  (Addison-Wesley, 2003). https://www.enterpriseintegrationpatterns.com/patterns/messaging/IdempotentReceiver.html (not opened)
- [S-AIP-100] Google AIP-100 *API design review FAQ*. https://google.aip.dev/100 (verified)
- [S-AIP-121] AIP-121 *Resource-oriented design*. https://google.aip.dev/121
- [S-AIP-134] AIP-134 *Standard methods: Update*. https://google.aip.dev/134
- [S-AIP-136] AIP-136 *Custom methods*. https://google.aip.dev/136
- [S-AIP-140] AIP-140 *Field names*. https://google.aip.dev/140 (verified)
- [S-AIP-151] AIP-151 *Long-running operations*. https://google.aip.dev/151
- [S-AIP-154] AIP-154 *Resource freshness validation (ETags)*. https://google.aip.dev/154
- [S-AIP-158] AIP-158 *Pagination*. https://google.aip.dev/158
- [S-AIP-180] AIP-180 *Backwards compatibility*. https://google.aip.dev/180
- [S-AIP-193] AIP-193 *Errors*. https://google.aip.dev/193
- [S-AIP-216] AIP-216 *States*. https://google.aip.dev/216
- [S-GCP-GUIDE] Google Cloud API design guide and changelog. https://docs.cloud.google.com/apis/design ;
  https://docs.cloud.google.com/apis/design/changelog
- [S-MSFT] Microsoft REST API Guidelines (Azure, Graph). https://github.com/microsoft/api-guidelines (verified)
- [S-ZALANDO] Zalando RESTful API and Event Guidelines. https://opensource.zalando.com/restful-api-guidelines/
  (rule content cited from knowledge; check rule numbers before quoting)
- [S-MAP] Patterns for API Design / Microservice API Patterns. https://api-patterns.org/ (verified)
- [S-FOWLER-RMM] Fowler, M. "Richardson Maturity Model: steps toward the glory of REST", 2010.
  https://www.martinfowler.com/articles/richardsonMaturityModel.html
- [S-FOWLER-TR] Fowler, M. "TolerantReader" (bliki). https://martinfowler.com/bliki/TolerantReader.html (not opened)

### 1.4 Learning resources

- [S-STYLEBOOK] API Stylebook. http://apistylebook.com/design/topics/
- [S-WILDE] "Getting APIs to Work" newsletter and channel. https://gettingapistowork.substack.com
- [S-APIEVANGELIST] API Evangelist. https://apievangelist.com/ ; provider page example
  https://providers.apievangelist.com/providers/vacuum/
- [S-POSTMAN-ACAD] Postman Academy. https://academy.postman.com
- [S-APISEC-U] APIsec University, API Security Fundamentals. https://apisecuniversity.com/courses/api-security-fundamentals
- [S-NORDIC-OAS32] Nordic APIs, "What's New in OpenAPI Specification v3.2.0?"
  https://nordicapis.com/whats-new-in-openapi-specification-v3-2-0/
- [S-NORDIC-RMM] Nordic APIs, "What is the Richardson Maturity Model?"
  https://nordicapis.com/what-is-the-richardson-maturity-model/
- [S-INFOQ-RMM] InfoQ, "Measuring REST", 2011. https://www.infoq.com/news/2011/05/measuring-rest/
- [S-INFOQ-GOOGLE] InfoQ, Google API design guide news, 2017.
  https://www.infoq.com/news/2017/03/google-api-design-guide/

### 1.5 Tools and scoring models

- [T-VACUUM-SRC] vacuum, `CalculateQualityScore`.
  https://github.com/daveshanley/vacuum/blob/main/statistics/statistics.go (verified source)
- [T-42C] 42Crunch, API Security Audit concepts.
  https://docs.42crunch.com/latest/content/concepts/api_contract_security_audit.htm (verified)
- [T-42C-TUT] 42Crunch, audit report tutorial. https://42crunch.com/tutorial-api-security-audit-report/
- [T-42C-ACTION] 42Crunch GitHub Action (min-score default 75). https://github.com/42Crunch/api-security-audit-action
- [T-42C-MS] Microsoft, 42Crunch onboarding guide (audit score >= 70).
  https://learn.microsoft.com/en-gb/azure/defender-for-cloud/onboarding-guide-42crunch
- [T-RMOA] Zuplo, "Announcing Rate My OpenAPI", 2023. https://zuplo.com/blog/announcing-rate-my-openapi (verified)
- [T-RMOA-SRC] Rate My OpenAPI source, public fork (created 2023-10-18) of the original
  repository, which no longer resolves: https://github.com/hackerup/rate-my-openapi/blob/HEAD/packages/core/src/rating-utils.ts ;
  .../common-rating-utils.ts ; .../docs-rating-utils.ts (verified source; current hosted
  scoring may differ)
- [T-TREBLLE] Treblle API Score / API Insights. https://blog.treblle.com/the-treblle-api-score ;
  https://docs.treblle.com/treblle/api-insights/
- [T-AYWH-COMPARE] Sturgeon, P. "Battle of the API Ratings: API Insights vs Rate my API",
  2024-01-10. https://apisyouwonthate.com/blog/api-insights-vs-rate-my-api/ (verified)
- [T-APIMATIC] APIMatic, Score My OpenAPI. https://www.apimatic.io/solution/score-my-openapi (verified)
- [T-POSTMAN] Postman, API Agent Score methodology. https://www.postman.com/ai/ai-ready-apis/methodology (verified)
- [T-INDITEX] Inditex API scoring, scoring system.
  https://inditextech.github.io/api-scoring-doc/scoring-system/microservice (verified)
- [T-ZALLY] Zalando Zally linter. https://github.com/zalando/zally
- [T-SPEAKEASY] Speakeasy OpenAPI linting. https://www.speakeasy.com/docs/prep-openapi/linting
- [T-GRAVITEE] Gravitee API Score. https://documentation.gravitee.io/apim/govern-apis/api-score
- [T-ROADIE] Roadie, Tech Insights for Backstage. https://roadie.io/blog/tech-insights-for-roadie-backstage/

### 1.6 Searches that found nothing (negative results)

- No 2023-2026 systematic literature review dedicated to REST/HTTP API design smells.
- No peer-reviewed study of LLM-based OpenAPI design review (only the thesis [P-NYSUS] and
  commercial claims [T-APIMATIC]).
- No published validation of any vendor scoring weights (vacuum, 42Crunch, Rate My OpenAPI,
  Treblle, APIMatic, Postman, Inditex).
- No public API-design scorecard from Spotify; Backstage-style scorecards are generic service
  maturity checks [T-ROADIE].
- No 2026 API design or governance book from O'Reilly or Manning found.

## 2. Standards, specifications and tools (status checked)

- [C-1] "RFC 9110: HTTP Semantics", https://www.rfc-editor.org/rfc/rfc9110.html (metadata: https://www.rfc-editor.org/rfc/rfc9110.json), accessed 2026-12-03.
- [C-2] "RFC 9111: HTTP Caching", https://www.rfc-editor.org/rfc/rfc9111.html, accessed 2026-12-03.
- [C-3] "RFC 9205: Building Protocols with HTTP" (BCP 56), https://www.rfc-editor.org/rfc/rfc9205.html, accessed 2026-12-03.
- [C-4] "RFC 5789: PATCH Method for HTTP", https://www.rfc-editor.org/rfc/rfc5789.html, accessed 2026-12-03.
- [C-5] "RFC 6585: Additional HTTP Status Codes", https://www.rfc-editor.org/rfc/rfc6585.html, accessed 2026-12-03.
- [C-6] "RFC 7240: Prefer Header for HTTP", https://www.rfc-editor.org/rfc/rfc7240.html, accessed 2026-12-03.
- [C-7] "RFC 8288: Web Linking", https://www.rfc-editor.org/rfc/rfc8288.html, accessed 2026-12-03.
- [C-8] "RFC 9457: Problem Details for HTTP APIs", https://www.rfc-editor.org/rfc/rfc9457.html, accessed 2026-12-03.
- [C-9] "RFC 9745: The Deprecation HTTP Response Header Field", https://www.rfc-editor.org/rfc/rfc9745.html, accessed 2026-12-03.
- [C-10] "RFC 8594: The Sunset HTTP Header Field", https://www.rfc-editor.org/rfc/rfc8594.html, accessed 2026-12-03.
- [C-11] "RateLimit header fields for HTTP", draft-ietf-httpapi-ratelimit-headers-12, https://datatracker.ietf.org/doc/draft-ietf-httpapi-ratelimit-headers/ (text: https://www.ietf.org/archive/id/draft-ietf-httpapi-ratelimit-headers-12.txt), accessed 2026-12-03.
- [C-12] "The Idempotency-Key HTTP Header Field", draft-ietf-httpapi-idempotency-key-header-09, https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/ (text: https://www.ietf.org/archive/id/draft-ietf-httpapi-idempotency-key-header-09.txt), accessed 2026-12-03.
- [C-13] "RFC 10008: The HTTP QUERY Method", https://www.rfc-editor.org/rfc/rfc10008.html and https://www.rfc-editor.org/info/rfc10008, accessed 2026-12-03.
- [C-14] "RFC 9530: Digest Fields", https://www.rfc-editor.org/rfc/rfc9530.html, accessed 2026-12-03.
- [C-15] "RFC 9421: HTTP Message Signatures", https://www.rfc-editor.org/rfc/rfc9421.html, accessed 2026-12-03.
- [C-16] "RFC 9651: Structured Field Values for HTTP", https://www.rfc-editor.org/rfc/rfc9651.html, accessed 2026-12-03.
- [C-17] "RFC 3339: Date and Time on the Internet: Timestamps", https://www.rfc-editor.org/rfc/rfc3339.html, accessed 2026-12-03.
- [C-18] "RFC 9557: Date and Time on the Internet: Timestamps with Additional Information", https://www.rfc-editor.org/rfc/rfc9557.html, accessed 2026-12-03.
- [C-19] "RFC 9562: Universally Unique IDentifiers (UUIDs)", https://www.rfc-editor.org/rfc/rfc9562.html, accessed 2026-12-03.
- [C-20] "RFC 6901: JavaScript Object Notation (JSON) Pointer", https://www.rfc-editor.org/rfc/rfc6901.html, accessed 2026-12-03.
- [C-21] "RFC 6902: JavaScript Object Notation (JSON) Patch", https://www.rfc-editor.org/rfc/rfc6902.html, accessed 2026-12-03.
- [C-22] "RFC 7396: JSON Merge Patch", https://www.rfc-editor.org/rfc/rfc7396.html, accessed 2026-12-03.
- [C-23] "RFC 8259: The JavaScript Object Notation (JSON) Data Interchange Format", https://www.rfc-editor.org/rfc/rfc8259.html, accessed 2026-12-03.
- [C-24] "RFC 7493: The I-JSON Message Format", https://www.rfc-editor.org/rfc/rfc7493.html, accessed 2026-12-03.
- [C-25] "RFC 9512: YAML Media Type", https://www.rfc-editor.org/rfc/rfc9512.html, accessed 2026-12-03.
- [C-26] "RFC 9727: api-catalog: A Well-Known URI and Link Relation to Help Discovery of APIs", https://www.rfc-editor.org/rfc/rfc9727.html, accessed 2026-12-03.
- [C-27] "OWASP Top 10 API Security Risks – 2023", https://api-security.owasp.org/editions/2023/en/0x11-t10 (redirected from owasp.org/API-Security/…), accessed 2026-12-03.
- [C-28] "RFC 9700: Best Current Practice for OAuth 2.0 Security" (BCP 240), https://www.rfc-editor.org/rfc/rfc9700.html, accessed 2026-12-03.
- [C-29] "The OAuth 2.1 Authorization Framework", draft-ietf-oauth-v2-1-17, https://datatracker.ietf.org/doc/draft-ietf-oauth-v2-1/, accessed 2026-12-03.
- [C-30] "RFC 8725: JSON Web Token Best Current Practices" (BCP 225), https://www.rfc-editor.org/rfc/rfc8725.html, accessed 2026-12-03.
- [C-31] "JSON Web Token Best Current Practices", draft-ietf-oauth-rfc8725bis-10 (state: RFC Ed Queue), https://datatracker.ietf.org/doc/draft-ietf-oauth-rfc8725bis/, accessed 2026-12-03.
- [C-32] "RFC 6750: The OAuth 2.0 Authorization Framework: Bearer Token Usage", https://www.rfc-editor.org/rfc/rfc6750.html, accessed 2026-12-03.
- [C-33] "Fetch Standard" (§3.3 CORS protocol; CORS protocol and HTTP caches; Basic safe CORS protocol setup), https://fetch.spec.whatwg.org/, accessed 2026-12-03.
- [C-34] "Standard Webhooks specification", https://github.com/standard-webhooks/standard-webhooks/blob/main/spec/standard-webhooks.md and https://www.standardwebhooks.com/, accessed 2026-12-03.
- [C-35] "HTML Living Standard §9.2 Server-sent events", https://html.spec.whatwg.org/multipage/server-sent-events.html, accessed 2026-12-03.
- [C-36] "RFC 6455: The WebSocket Protocol", https://www.rfc-editor.org/rfc/rfc6455.html, accessed 2026-12-03.
- [C-37] "AsyncAPI Specification 3.1.0", https://www.asyncapi.com/docs/reference/specification/v3.1.0, accessed 2026-12-03.
- [C-38] "AsyncAPI spec release v3.1.0" (release notes), https://github.com/asyncapi/spec/releases/tag/v3.1.0, accessed 2026-12-03.
- [C-39] "CloudEvents – Version 1.0.2 specification", https://github.com/cloudevents/spec/blob/v1.0.2/cloudevents/spec.md (main branch reads "Version 1.0.3-wip": https://github.com/cloudevents/spec/blob/main/cloudevents/spec.md), accessed 2026-12-03.
- [C-40] "CloudEvents HTTP Protocol Binding 1.0.2", https://github.com/cloudevents/spec/blob/v1.0.2/cloudevents/bindings/http-protocol-binding.md, accessed 2026-12-03 (`ce-*` header naming not re-read today).
- [C-41] "OpenAPI Specification v3.2.0", https://spec.openapis.org/oas/v3.2.0.html, accessed 2026-12-03.
- [C-42] "OpenAPI Specification v3.2.1" (revision history), https://spec.openapis.org/oas/v3.2.1.html, accessed 2026-12-03.
- [C-43] "OpenAPI Specification v3.1.2" (revision history), https://spec.openapis.org/oas/v3.1.2.html, and index https://spec.openapis.org/oas/, accessed 2026-12-03.
- [C-44] "Arazzo Specification v1.1.0", https://spec.openapis.org/arazzo/v1.1.0.html, accessed 2026-12-03.
- [C-45] "Overlay Specification v1.2.0", https://spec.openapis.org/overlay/v1.2.0.html, accessed 2026-12-03.
- [C-46] "JSON Schema – Specification", https://json-schema.org/specification, accessed 2026-12-03.
- [C-47] "JSON:API — Latest Specification (v1.1)", https://jsonapi.org/format/1.1/, accessed 2026-12-03.
- [C-48] "GraphQL Specification Versions", https://spec.graphql.org/, accessed 2026-12-03.
- [C-49] "GraphQL September 2025 Changelog", https://github.com/graphql/graphql-spec/blob/main/changelogs/September2025.md, accessed 2026-12-03.
- [C-50] "GraphQL September 2026 Changelog", https://github.com/graphql/graphql-spec/blob/main/changelogs/September2026.md, accessed 2026-12-03.
- [C-51] "GraphQL over HTTP – September 2026", https://http-spec.graphql.org/September2026/, accessed 2026-12-03.
- [C-52] "GraphQL Cursor Connections Specification", https://relay.dev/graphql/connections.htm, accessed 2026-12-03.
- [C-53] "Model Context Protocol – Transports (2025-11-25)", https://modelcontextprotocol.io/specification/2025-11-25/basic/transports (latest revision: https://modelcontextprotocol.io/specification/2026-07-28), accessed 2026-12-03.
- [C-54] "Asynchronous Request-Reply Pattern – Azure Architecture Center", https://learn.microsoft.com/en-us/azure/architecture/patterns/async-request-reply (ms.date 2026-03-30), accessed 2026-12-03.
- [C-55] "EventSource – Web APIs | MDN", https://developer.mozilla.org/en-US/docs/Web/API/EventSource, accessed 2026-12-03.
- [C-56] "Module ngx_http_proxy_module" (proxy_buffering, X-Accel-Buffering), https://nginx.org/en/docs/http/ngx_http_proxy_module.html, accessed 2026-12-03.
- [C-57] "Streaming messages – Claude API docs", https://platform.claude.com/docs/en/build-with-claude/streaming, accessed 2026-12-03.
- [C-58] "Streaming API responses – OpenAI API docs", https://developers.openai.com/api/docs/guides/streaming-responses, and "Responses streaming events" reference https://developers.openai.com/api/reference/resources/responses/streaming-events, accessed 2026-12-03.
- [C-59] "Create chat completion – OpenAI API reference", https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create, accessed 2026-12-03.
- [C-60] "Spectral OWASP API Security ruleset", https://github.com/stoplightio/spectral-owasp-ruleset (rules from https://raw.githubusercontent.com/stoplightio/spectral-owasp-ruleset/main/src/ruleset.ts), accessed 2026-12-03.
- [C-61] "WebSockets Standard" (WebSocket interface IDL), https://websockets.spec.whatwg.org/, accessed 2026-12-03.
- [C-62] "Schemathesis documentation" and "Checks reference", https://schemathesis.readthedocs.io/en/stable/ and https://schemathesis.readthedocs.io/en/stable/reference/checks/; releases https://github.com/schemathesis/schemathesis/releases, accessed 2026-12-03.
- [C-63] "Redocly CLI commands" and "score", https://redocly.com/docs/cli/commands and https://redocly.com/docs/cli/commands/score; releases https://github.com/Redocly/redocly-cli/releases, accessed 2026-12-03.
- [C-64] "vacuum – OpenAPI, AsyncAPI, Arazzo and JSON Schema linter" (README), https://github.com/daveshanley/vacuum and https://quobix.com/vacuum/, accessed 2026-12-03.
- [C-65] "Buf – Breaking change rules and categories", https://buf.build/docs/breaking/rules/; releases https://github.com/bufbuild/buf/releases, accessed 2026-12-03.
- [C-66] "AIP-180: Backwards compatibility", https://google.aip.dev/180, accessed 2026-12-03.
- [C-67] "Google API Linter", https://linter.aip.dev/; releases https://github.com/googleapis/api-linter/releases, accessed 2026-12-03.
- [C-68] "Spectral" releases (v6.17.0 notes: "OpenAPI 3.2 support"), https://github.com/stoplightio/spectral/releases, accessed 2026-12-03.
- [C-69] "vacuum statistics.go – CalculateQualityScore", https://github.com/daveshanley/vacuum/blob/main/statistics/statistics.go, and "vacuum report command", https://quobix.com/vacuum/commands/report/, accessed 2026-12-03.
- [C-70] "oasdiff" (site and README), https://www.oasdiff.com/ and https://github.com/oasdiff/oasdiff, accessed 2026-12-03.
- [C-71] "opticdev/optic" (repository archived per GitHub API), https://github.com/opticdev/optic, accessed 2026-12-03.
- [C-72] "Zally – OpenAPI linter", https://github.com/zalando/zally, accessed 2026-12-03.
- [C-73] "Prism – mock server and validation proxy", https://github.com/stoplightio/prism, accessed 2026-12-03.
- [C-74] "42Crunch – API contract security audit", https://docs.42crunch.com/latest/content/concepts/api_contract_security_audit.htm, accessed 2026-12-03.
- [C-75] "Rate My OpenAPI Has Shut Down (It Rated Itself) | Zuplo", https://ratemyopenapi.com/, accessed 2026-12-03.
- [C-76] "Announcing Rate My OpenAPI" (historical categories), https://zuplo.com/blog/announcing-rate-my-openapi, and "zuplo/rate-my-openapi", https://github.com/zuplo/rate-my-openapi, accessed 2026-12-03.

## 3. API providers: guidelines, versioning and lifecycle policies

All accessed 2026-12-03.

### Stripe
- [O-S1] "APIs as infrastructure: future-proofing Stripe with versioning", Stripe blog, August 2017. https://stripe.com/blog/api-versioning (accessed 2026-12-03)
- [O-S2] "Versioning", Stripe API reference. https://docs.stripe.com/api/versioning (accessed 2026-12-03)
- [O-S3] "Upgrade your integration", Stripe docs. https://docs.stripe.com/upgrades (accessed 2026-12-03)
- [O-S4] "Introducing Stripe's new API release process", Stripe blog, 1 October 2024. https://stripe.com/blog/introducing-stripes-new-api-release-process (accessed 2026-12-03)
- [O-S5] "Designing robust and predictable APIs with idempotency", Stripe blog, 22 February 2017. https://stripe.com/blog/idempotency (accessed 2026-12-03)
- [O-S6] "Idempotent requests", Stripe API reference. https://docs.stripe.com/api/idempotent_requests (accessed 2026-12-03)
- [O-S7] "API v2 overview", Stripe docs. https://docs.stripe.com/api-v2-overview (accessed 2026-12-03)
- [O-S8] "Errors", Stripe API reference. https://docs.stripe.com/api/errors (accessed 2026-12-03)
- [O-S9] "Pagination", Stripe API reference. https://docs.stripe.com/api/pagination (accessed 2026-12-03)
- [O-S10] "Expanding Responses", Stripe API reference. https://docs.stripe.com/api/expanding_objects (accessed 2026-12-03)
- [O-S11] "Designing APIs for Humans: Object IDs", Stripe developer advocacy on DEV Community (stripe org), 2022. https://dev.to/stripe/designing-apis-for-humans-object-ids-3o5a (accessed 2026-12-03)
- [O-S12] "API keys", Stripe docs. https://docs.stripe.com/keys (accessed 2026-12-03)
- [O-S13] "How should Stripe deprecate APIs? (~2016)", Irrational Exuberance, a repost of a former Stripe internal strategy document *(secondary)*. https://lethain.com/api-deprecation-strategy/ (accessed 2026-12-03)
- [O-S14] "How API changes flow into Stripe's developer products", stripe.dev blog, 15 June 2026. https://stripe.dev/blog/how-api-changes-flow-into-stripes-developer-products (accessed 2026-12-03)

### GitHub
- [O-G1] "API Versions", GitHub Docs. https://docs.github.com/en/rest/about-the-rest-api/api-versions (accessed 2026-12-03)
- [O-G2] "To infinity and beyond: enabling the future of GitHub's REST API with API versioning", GitHub Blog, 28 November 2022. https://github.blog/developer-skills/github/to-infinity-and-beyond-enabling-the-future-of-githubs-rest-api-with-api-versioning/ (accessed 2026-12-03)
- [O-G3] "REST API version 2026-03-10 is now available", GitHub Changelog. https://github.blog/changelog/2026-03-10-rest-api-version-2026-03-10-is-now-available (accessed 2026-12-03)
- [O-G4] "Breaking changes", GitHub REST API docs. https://docs.github.com/en/rest/about-the-rest-api/breaking-changes (accessed 2026-12-03)
- [O-G5] "Breaking changes", GitHub GraphQL API docs. https://docs.github.com/en/graphql/overview/breaking-changes (accessed 2026-12-03)
- [O-G6] "Using pagination in the REST API", GitHub Docs. https://docs.github.com/en/rest/using-the-rest-api/using-pagination-in-the-rest-api (accessed 2026-12-03)
- [O-G7] "Rate limits for the REST API", GitHub Docs. https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api (accessed 2026-12-03)
- [O-G8] "Best practices for using the REST API", GitHub Docs. https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api (accessed 2026-12-03)

### Twitter / X and Reddit
- [O-T1] "Changes coming in Version 1.1 of the Twitter API", Twitter Developer Blog, 2012 *(excerpt only)*. https://blog.x.com/developer/en_us/a/2012/changes-coming-to-twitter-api (accessed 2026-12-03)
- [O-T2] "Twitter Officially Launches v1.1 Of Its API, Developers Have Until March 5, 2013 To Switch", TechCrunch, 5 September 2012 *(secondary, excerpt only)*. https://techcrunch.com/2012/09/05/twitter-officially-launches-v1-1-of-its-api-developers-have-until-march-5-2013-to-switch (accessed 2026-12-03)
- [O-T3] "Twitterrific, Tweetbot app store removal" (Twitter API rules), TechCrunch, 19 January 2023 *(secondary, excerpt only)*. https://techcrunch.com/2023/01/19/twitterrific-tweetbot-app-store-removal-twitter-api (accessed 2026-12-03)
- [O-T4] "Twitter Confirms Third-Party Apps Like Tweetbot Were Intentionally Blocked", MacRumors, 17 January 2023 *(secondary, excerpt only)*. https://www.macrumors.com/2023/01/17/twitter-third-party-apps-intentionally-blocked (accessed 2026-12-03)
- [O-T5] "Twitter to end free access to its API", TechCrunch, 1 February 2023 *(secondary)*. https://techcrunch.com/2023/02/01/twitter-to-end-free-access-to-its-api/ (accessed 2026-12-03)
- [O-T7] "Twitter's restrictive API may leave researchers out in the cold", TechCrunch, 14 February 2023 *(secondary, excerpt only)*. https://techcrunch.com/2023/02/14/twitters-restrictive-api-may-leave-researchers-out-in-the-cold/ (accessed 2026-12-03)
- [O-T8] "Migration overview" (X API v1.1 to v2), X developer docs. https://docs.x.com/x-api/migrate/overview (accessed 2026-12-03)
- [O-T9] "Popular third-party Reddit app Apollo is shutting down as a result of Reddit's new API pricing", TechCrunch, 8 June 2023 *(secondary, excerpt only)*. https://techcrunch.com/2023/06/08/popular-third-party-reddit-app-apollo-is-shutting-down-as-a-result-of-reddits-new-api-pricing/ (accessed 2026-12-03)

### Google AIPs
- [O-A1] "AIP-1: AIP Purpose and Guidelines". https://google.aip.dev/1 (accessed 2026-12-03)
- [O-A2] "AIP-100: API Design Review FAQ". https://google.aip.dev/100 (accessed 2026-12-03)
- [O-A3] "AIP-121: Resource-oriented design". https://google.aip.dev/121 (accessed 2026-12-03)
- [O-A4] "AIP-122: Resource names". https://google.aip.dev/122 (accessed 2026-12-03)
- [O-A5] "AIP-132: Standard methods: List". https://google.aip.dev/132 (accessed 2026-12-03)
- [O-A6] "AIP-158: Pagination". https://google.aip.dev/158 (accessed 2026-12-03)
- [O-A7] "AIP-134: Standard methods: Update". https://google.aip.dev/134 (accessed 2026-12-03)
- [O-A8] "AIP-136: Custom methods". https://google.aip.dev/136 (accessed 2026-12-03)
- [O-A9] "AIP-151: Long-running operations". https://google.aip.dev/151 (accessed 2026-12-03)
- [O-A10] "AIP-154: Resource freshness validation" (ETags). https://google.aip.dev/154 (accessed 2026-12-03)
- [O-A11] "AIP-155: Request identification". https://google.aip.dev/155 (accessed 2026-12-03)
- [O-A12] "AIP-180: Backwards compatibility". https://google.aip.dev/180 (accessed 2026-12-03)
- [O-A13] "AIP-181: Stability levels". https://google.aip.dev/181 (accessed 2026-12-03)
- [O-A14] "AIP-185: API Versioning". https://google.aip.dev/185 (accessed 2026-12-03)
- [O-A15] "AIP-193: Errors". https://google.aip.dev/193 (accessed 2026-12-03)
- Note: AIP-131 (Get), AIP-133 (Create) and AIP-135 (Delete) were not fetched individually. The standard-method rules cited come from AIP-121, AIP-132 and AIP-134.

### Microsoft
- [O-M1] "Microsoft Azure REST API Guidelines", microsoft/api-guidelines (vNext). https://github.com/microsoft/api-guidelines/blob/vNext/azure/Guidelines.md (accessed 2026-12-03)
- [O-M2] "Considerations for Service Design", microsoft/api-guidelines (vNext). https://github.com/microsoft/api-guidelines/blob/vNext/azure/ConsiderationsForServiceDesign.md (accessed 2026-12-03)
- [O-M3] "Versioning policy for Azure services, SDKs, and CLI tools", Microsoft Learn. https://learn.microsoft.com/en-us/azure/developer/intro/azure-service-sdk-tool-versioning (accessed 2026-12-03)
- [O-M4] "Azure's approach to versioning and avoiding breaking changes", Azure SDK Blog, 6 March 2023. https://devblogs.microsoft.com/azure-sdk/azure-approach-to-versioning-and-avoiding-breaking-changes/ (accessed 2026-12-03)
- [O-M5] "Microsoft Graph REST API Guidelines", microsoft/api-guidelines (vNext). https://github.com/microsoft/api-guidelines/blob/vNext/graph/GuidelinesGraph.md (accessed 2026-12-03)
- [O-M6] "Versioning, support, and breaking change policies for Microsoft Graph", Microsoft Learn. https://learn.microsoft.com/en-us/graph/versioning-and-support (accessed 2026-12-03)
- [O-M7] "Deprecation guidelines", Microsoft Graph, microsoft/api-guidelines. https://github.com/microsoft/api-guidelines/blob/vNext/graph/articles/deprecation.md (accessed 2026-12-03)

### AWS
- [O-W1] "10 Lessons from 10 Years of Amazon Web Services", All Things Distributed (AWS CTO), March 2016. https://www.allthingsdistributed.com/2016/03/10-lessons-from-10-years-of-aws.html (accessed 2026-12-03)
- [O-W2] "Query requests for Amazon EC2", Amazon EC2 API Reference. https://docs.aws.amazon.com/AWSEC2/latest/APIReference/Query-Requests.html (accessed 2026-12-03)
- [O-W3] "Ensuring idempotency in Amazon EC2 API requests", Amazon EC2 Developer Guide. https://docs.aws.amazon.com/ec2/latest/devguide/ec2-api-idempotency.html (accessed 2026-12-03)
- [O-W4] "Making retries safe with idempotent APIs", Amazon Builders' Library. https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/ (accessed 2026-12-03)

### Shopify
- [O-SH1] "About Shopify API versioning", Shopify.dev. https://shopify.dev/docs/api/usage/versioning (accessed 2026-12-03)
- [O-SH2] "Paginating results with GraphQL", Shopify.dev. https://shopify.dev/docs/api/usage/pagination-graphql (accessed 2026-12-03)
- [O-SH3] "Starting April 2025, new public apps submitted to Shopify App Store must use GraphQL", Shopify developer changelog *(excerpt only)*. https://shopify.dev/changelog/starting-april-2025-new-public-apps-submitted-to-shopify-app-store-must-use-graphql (accessed 2026-12-03)
- [O-SH4] "REST Admin API reference", Shopify.dev *(excerpt only)*. https://shopify.dev/docs/api/admin-rest (accessed 2026-12-03)

### Salesforce
- [O-SF1] "API End-of-Life Policy", Salesforce REST API Developer Guide *(excerpt only; the full page returned HTTP 403 to fetches)*. https://developer.salesforce.com/docs/atlas.en-us.api_rest.meta/api_rest/api_rest_eol.htm (accessed 2026-12-03)

### Twilio
- [O-TW1] "Work with Twilio API responses", Twilio Docs. https://www.twilio.com/docs/usage/twilios-response (accessed 2026-12-03)

### Slack
- [O-SL1] "Web API", Slack developer docs. https://docs.slack.dev/apis/web-api/ (accessed 2026-12-03)
- [O-SL2] "Pagination", Slack developer docs. https://docs.slack.dev/apis/web-api/pagination (accessed 2026-12-03)
- [O-SL3] "Rate limit changes for non-Marketplace apps", Slack developer changelog, 29 May 2025. https://docs.slack.dev/changelog/2025/05/29/rate-limit-changes-for-non-marketplace-apps (accessed 2026-12-03)

### LinkedIn
- [O-LI1] "LMS API Documentation Versioning", LinkedIn on Microsoft Learn. https://learn.microsoft.com/en-us/linkedin/marketing/versioning (accessed 2026-12-03)
- [O-LI2] "Under the hood: How we built API versioning for LinkedIn Marketing APIs", LinkedIn Engineering Blog, 14 June 2022. https://www.linkedin.com/blog/engineering/marketing/under-the-hood-how-we-built-api-versioning-for-linkedin-market (accessed 2026-12-03)

### Zalando, PayPal, Heroku, adidas, Atlassian
- [O-Z1] "Zalando RESTful API and Event Guidelines". https://opensource.zalando.com/restful-api-guidelines/ (accessed 2026-12-03)
- [O-PP1] "API responses", PayPal Developer. https://developer.paypal.com/api/rest/responses/ (accessed 2026-12-03)
- [O-PP2] "Idempotency", PayPal Developer. https://developer.paypal.com/api/rest/reference/idempotency/ (accessed 2026-12-03)
- [O-PP3] "PayPal API Style Guide" (api-style-guide.md), community fork of the archived paypal/api-standards repository *(fork of the primary source)*. https://github.com/KuSh/api-standards/blob/master/api-style-guide.md (accessed 2026-12-03)
- [O-H1] "HTTP API Design Guide" (extracted from the Heroku Platform API), interagent/http-api-design: `en/foundations/require-versioning-in-the-accepts-header.md`, `en/foundations/divide-large-responses-across-requests-with-ranges.md`, `en/responses/generate-structured-errors.md`, `en/responses/show-rate-limit-status.md` and `en/foundations/provide-request-ids-for-introspection.md`. https://github.com/interagent/http-api-design (accessed 2026-12-03)
- [O-AD1] "Changes and Versioning", adidas API Guidelines. https://adidas.gitbook.io/api-guidelines/rest-api-guidelines/evolution/versioning.md (accessed 2026-12-03)
- [O-AD2] "API First", adidas API Guidelines. https://adidas.gitbook.io/api-guidelines/general-guidelines/api-first.md (accessed 2026-12-03)
- [O-AD3] "adidas API Guidelines" (landing page). https://adidas.gitbook.io/api-guidelines (accessed 2026-12-03)
- [O-AT1] "Atlassian REST API policy", Atlassian Developer. https://developer.atlassian.com/platform/marketplace/atlassian-rest-api-policy/ (accessed 2026-12-03)
- [O-AT2] "RFC-19: Deprecation of Confluence Cloud REST API v1 Endpoints", Atlassian Developer Community. https://community.developer.atlassian.com/t/rfc-19-deprecation-of-confluence-cloud-rest-api-v1-endpoints/71752/8 (accessed 2026-12-03)

### GraphQL
- [O-GQ1] "Schema Design", graphql.org. https://graphql.org/learn/schema-design/ (accessed 2026-12-03)
- [O-GQ2] "Schema Change Management", graphql.org. https://www.graphql.org/learn/governance-versioning/ (accessed 2026-12-03)
- [O-NF1] "How Netflix Scales its API with GraphQL Federation (Part 2)", Netflix Technology Blog, December 2020, via a syndicated mirror *(secondary, excerpt only; the original at netflixtechblog.com returned HTTP 403)*. https://noise.getoto.net/2020/12/11/how-netflix-scales-its-api-with-graphql-federation-part-2/ (accessed 2026-12-03)
- [O-NF2] "Scaling GraphQL at Netflix", InfoQ, October 2022 *(secondary, excerpt only)*. https://www.infoq.com/news/2022/10/scaling-graphql-netflix/ (accessed 2026-12-03)

### Standards and tools
- [O-R1] "RFC 9745: The Deprecation HTTP Response Header Field", IETF, March 2025. https://www.rfc-editor.org/rfc/rfc9745.html (accessed 2026-12-03)
- [O-R2] "RFC 8594: The Sunset HTTP Header Field", IETF, May 2019. https://www.rfc-editor.org/rfc/rfc8594.html (accessed 2026-12-03)
- [O-R3] "RFC 9457: Problem Details for HTTP APIs", IETF, July 2023. https://www.rfc-editor.org/rfc/rfc9457.html (accessed 2026-12-03)
- [O-R4] "The Idempotency-Key HTTP Header Field" (draft-ietf-httpapi-idempotency-key-header-09), IETF Datatracker. https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/ (accessed 2026-12-03)
- [O-P1] "Introduction", Pact docs. https://docs.pact.io/ (accessed 2026-12-03)
- [O-P2] "What is Pact good for?", Pact docs. https://docs.pact.io/getting_started/what_is_pact_good_for (accessed 2026-12-03)

### Gaps in the provider survey

- **Not verified:** a Twilio versioning or deprecation policy, Salesforce's current supported range, an AWS-wide notice policy, LinkedIn and Atlassian error formats, the lifecycle sections of PayPal's style guide, Shopify idempotency, and GitHub REST error format and idempotency.
- **Stripe's API review** is documented first-hand only through 2026 tooling [O-S14] and a 2017 mention [O-S1]. The mandatory-sign-off policy comes from a roughly 2016 repost [O-S13].
- **Twitter/X** history rests on press reporting by necessity. The legacy developer.x.com docs page refused automated fetching.
