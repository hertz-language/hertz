# Python ecosystem compatibility matrix

This is a test plan. No package below should be considered verified until a test result is recorded.

## Status values
- Not tested
- Import passed
- Smoke test passed
- Integration tests passed
- Partial / workaround required
- Unsupported
- Regression

## Package matrix

| Category | Package | Version tested | Platform | Install | Import | Integration | Native extension | Notes |
|---|---|---|---|---|---|---|---|---|
| Scientific | NumPy | — | — | Not tested | Not tested | Not tested | — | |
| Scientific | SciPy | — | — | Not tested | Not tested | Not tested | — | |
| Data | Pandas | — | — | Not tested | Not tested | Not tested | — | |
| Data | Polars | — | — | Not tested | Not tested | Not tested | — | |
| ML | PyTorch | — | — | Not tested | Not tested | Not tested | — | |
| ML | TensorFlow | — | — | Not tested | Not tested | Not tested | — | |
| ML | JAX | — | — | Not tested | Not tested | Not tested | — | |
| ML | Transformers | — | — | Not tested | Not tested | Not tested | — | |
| ML | scikit-learn | — | — | Not tested | Not tested | Not tested | — | |
| Backend | FastAPI | — | — | Not tested | Not tested | Not tested | — | |
| Backend | Django | — | — | Not tested | Not tested | Not tested | — | |
| Backend | Flask | — | — | Not tested | Not tested | Not tested | — | |
| Backend | Pydantic | — | — | Not tested | Not tested | Not tested | — | |
| Backend | SQLAlchemy | — | — | Not tested | Not tested | Not tested | — | |
| HTTP | Requests | — | — | Not tested | Not tested | Not tested | — | |
| HTTP | HTTPX | — | — | Not tested | Not tested | Not tested | — | |
| Vision | OpenCV | — | — | Not tested | Not tested | Not tested | — | |
| Imaging | Pillow | — | — | Not tested | Not tested | Not tested | — | |
| Security | cryptography | — | — | Not tested | Not tested | Not tested | — | |
| XML | lxml | — | — | Not tested | Not tested | Not tested | — | |
| Cloud | Boto3 | — | — | Not tested | Not tested | Not tested | — | |
| Database | PyMongo | — | — | Not tested | Not tested | Not tested | — | |
| Testing | pytest | — | — | Not tested | Not tested | Not tested | — | |
| Packaging | pip | — | — | Not tested | Not tested | Not tested | — | |

## Required test record
For each package, add exact package and dependency versions, Python version, Hertz version/commit, OS, CPU architecture, wheel tags, install command, import result, representative API tests, callbacks/exceptions tested, known limitations and CI log links.
