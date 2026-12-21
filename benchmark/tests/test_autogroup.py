import json
import runpy
import subprocess
import sys
from pathlib import Path

import pytest


@pytest.fixture(scope='module')
def autogroup():
    return runpy.run_path(str(Path(__file__).parents[1] / 'analysis-scripts' / 'autogroup.py'))


@pytest.mark.parametrize(
    ('read_bytes', 'read_runtime', 'write_bytes', 'write_runtime', 'expected'),
    [
        (1_000_000_000, 1000, 0, 0, 8.0),
        (0, 0, 1_000_000_000, 1000, 8.0),
        (0, 0, 1_000_000_000, 2000, 4.0),
        (0, 1000, 1_000_000_000, 1000, 8.0),
        (0, 1000, 0, 0, 0.0),
    ],
)
def test_fio_throughput(autogroup, tmp_path, read_bytes, read_runtime, write_bytes, write_runtime, expected):
    output = tmp_path / 'fio.json'
    output.write_text(
        json.dumps(
            {
                'jobs': [
                    {
                        'read': {'io_bytes': read_bytes, 'runtime': read_runtime},
                        'write': {'io_bytes': write_bytes, 'runtime': write_runtime},
                    }
                ]
            }
        )
    )

    assert autogroup['parse_benchmark_file'](str(output)) == expected


def test_fio_zero_runtime_is_not_reported(autogroup, tmp_path):
    output = tmp_path / 'fio.json'
    output.write_text(
        json.dumps(
            {
                'jobs': [
                    {
                        'read': {'io_bytes': 0, 'runtime': 0},
                        'write': {'io_bytes': 0, 'runtime': 0},
                    }
                ]
            }
        )
    )

    with pytest.warns(UserWarning):
        assert autogroup['parse_benchmark_file'](str(output)) is None


def test_write_iteration_is_included_in_json_output(tmp_path):
    iteration = tmp_path / '0'
    iteration.mkdir()
    (iteration / 'fio.sequential_write.json').write_text(
        json.dumps(
            {
                'jobs': [
                    {
                        'read': {'io_bytes': 0, 'runtime': 0},
                        'write': {'io_bytes': 1_000_000_000, 'runtime': 1000},
                    }
                ]
            }
        )
    )
    output = tmp_path / 'summary.json'
    script = Path(__file__).parents[1] / 'analysis-scripts' / 'autogroup.py'

    subprocess.run(
        [sys.executable, str(script), '--base-dir', str(tmp_path), '--json-output', str(output)],
        check=True,
        capture_output=True,
        text=True,
    )

    assert json.loads(output.read_text()) == [{'throughputs': [8.0], 'count': 1}]
