from pathlib import Path

import pytest
from benchmarks.client_benchmark import ClientBenchmark
from omegaconf import OmegaConf


@pytest.mark.parametrize('backpressure', [False, True])
@pytest.mark.parametrize('read_part_size', [None, 8388608, '8388608'])
def test_read_part_size_argument(backpressure, read_part_size):
    cfg = OmegaConf.load(Path(__file__).parents[1] / 'conf' / 'config.yaml')
    cfg.s3_bucket = 'test-bucket'
    cfg.read_part_size = read_part_size
    benchmark = ClientBenchmark(cfg, {}, backpressure=backpressure)
    benchmark.executable_path = 'client_benchmark'

    command = benchmark.get_command()

    if read_part_size is None:
        assert '--part-size' not in command.args
    else:
        part_size_index = command.args.index('--part-size')
        assert command.args[part_size_index + 1] == '8388608'
    assert all(isinstance(arg, str) for arg in command.args)
