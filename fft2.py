import numpy

array = [[1, 6, 7, 8], [13, 6, 37, 8], [12, 6, 72, 82], [12, 6, 2, 82]]
for i in array:
    for element in i:
        print(element, end="")
        print(", ", end="")
result = numpy.fft.fft2(array)

print(array)
print(result)
