import { Skeleton } from "../ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "../ui/table";


// Props for the table skeleton component
interface TableSkeletonProps {
  // Number of rows, defaults to 5 if not provided.
  rows?: number;
  // Number of columns, defaults to 4 if not provided.
  columns?: number;
  // Optional headers for the table, if provided will override columns.
  headers?: string[];
}

// Shadcn table skeleton component with options
export default function TableSkeleton({ rows = 5, columns = 4, headers }: TableSkeletonProps) {
  const colCount = headers?.length ?? columns;

  return (
    <Table className="w-full mx-auto">
      <TableHeader>
        <TableRow>
          {headers
            ? headers.map((header, i) => (
              <TableHead key={i}>
                {header}
              </TableHead>
            ))
            : [...Array(columns)].map((_, i) => (
              <TableHead key={i}>
                <Skeleton className="h-3 w-full" />
              </TableHead>
            ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {[...Array(rows)].map((_, i) => (
          <TableRow key={i}>
            {[...Array(colCount)].map((_, j) => (
              <TableCell key={j}>
                <Skeleton className="h-5 w-full" />
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

