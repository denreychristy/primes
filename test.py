# Primes - Test Suite

# ================================================================================================ #
# Imports

from random import randint
from time import time

from primes import is_prime, next_prime, prime_factors, co_prime

# ================================================================================================ #

def f_print(n: int):
	print(f'{n:,}')

# ================================================================================================ #

n1 = randint(1, 100)
n2 = randint(1, 100)
print(n1, n2, co_prime(n1, n2))